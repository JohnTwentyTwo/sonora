use std::fs::File;
use std::path::Path;
use symphonia::core::audio::{AudioBufferRef, Signal};
use symphonia::core::codecs::{CodecType, Decoder, DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;

/// Preserves exact integer sample values from lossless decoders (16-bit & 24-bit FLAC/ALAC/WAV)
/// so Exclusive mode can output bit-perfect PCM without any float round-trip.
#[derive(Debug, Clone)]
pub enum SamplePacket {
    /// Interleaved 16-bit signed integer PCM.
    I16(Vec<i16>),
    /// Interleaved 32-bit signed integer PCM (24-bit sources are left-aligned in the upper 24 bits).
    I32(Vec<i32>),
    /// Interleaved 32-bit float PCM ([-1.0, 1.0]).
    F32(Vec<f32>),
}

impl SamplePacket {
    pub fn total_samples(&self) -> usize {
        match self {
            SamplePacket::I16(v) => v.len(),
            SamplePacket::I32(v) => v.len(),
            SamplePacket::F32(v) => v.len(),
        }
    }

    #[inline]
    pub fn sample_i16(&self, idx: usize) -> i16 {
        match self {
            SamplePacket::I16(v) => v[idx],
            SamplePacket::I32(v) => (v[idx] >> 16) as i16,
            SamplePacket::F32(v) => (v[idx].clamp(-1.0, 1.0) * 32767.0).round() as i16,
        }
    }

    #[inline]
    pub fn sample_i32(&self, idx: usize) -> i32 {
        match self {
            SamplePacket::I16(v) => (v[idx] as i32) << 16,
            SamplePacket::I32(v) => v[idx],
            SamplePacket::F32(v) => (v[idx].clamp(-1.0, 1.0) as f64 * 2147483647.0).round() as i32,
        }
    }

    #[inline]
    pub fn sample_f32(&self, idx: usize) -> f32 {
        match self {
            SamplePacket::I16(v) => v[idx] as f32 / 32768.0,
            SamplePacket::I32(v) => (v[idx] as f64 / 2147483648.0) as f32,
            SamplePacket::F32(v) => v[idx],
        }
    }
}

#[derive(Debug, Clone)]
pub struct TrackFormat {
    pub codec: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
    pub duration_ms: u64,
    pub bitrate_kbps: u32,
}

pub struct TrackDecoder {
    format_reader: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track_id: u32,
    pub info: TrackFormat,
    time_base: Option<symphonia::core::units::TimeBase>,
    frames_decoded: u64,
}

fn codec_display_name(codec: CodecType, ext: &str) -> String {
    use symphonia::core::codecs::*;
    match codec {
        CODEC_TYPE_FLAC => "FLAC".into(),
        CODEC_TYPE_ALAC => "ALAC".into(),
        CODEC_TYPE_MP3 => "MP3".into(),
        CODEC_TYPE_AAC => "AAC".into(),
        CODEC_TYPE_VORBIS => "OGG".into(),
        CODEC_TYPE_OPUS => "OPUS".into(),
        CODEC_TYPE_PCM_S16LE
        | CODEC_TYPE_PCM_S16BE
        | CODEC_TYPE_PCM_S24LE
        | CODEC_TYPE_PCM_S24BE
        | CODEC_TYPE_PCM_S32LE
        | CODEC_TYPE_PCM_S32BE
        | CODEC_TYPE_PCM_F32LE
        | CODEC_TYPE_PCM_F64LE => "WAV".into(),
        _ => ext.to_ascii_uppercase(),
    }
}

impl TrackDecoder {
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("open audio file: {e}"))?;
        let file_size = file.metadata().map(|m| m.len()).unwrap_or(0);
        let mss = MediaSourceStream::new(Box::new(file), Default::default());

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let mut hint = Hint::new();
        if !ext.is_empty() {
            hint.with_extension(&ext);
        }

        let probed = symphonia::default::get_probe()
            .format(
                &hint,
                mss,
                &FormatOptions {
                    enable_gapless: true,
                    ..Default::default()
                },
                &MetadataOptions::default(),
            )
            .map_err(|e| format!("probe audio: {e}"))?;

        let format_reader = probed.format;
        let track = format_reader
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .ok_or_else(|| "No playable audio stream found".to_string())?;

        let track_id = track.id;
        let cp = &track.codec_params;
        let sample_rate = cp.sample_rate.unwrap_or(44100);
        let channels = cp.channels.map(|c| c.count() as u16).unwrap_or(2);
        let bits_per_sample = cp
            .bits_per_sample
            .or(cp.bits_per_coded_sample)
            .unwrap_or(16) as u16;
        let time_base = cp.time_base;

        let duration_ms = if let (Some(n_frames), Some(tb)) = (cp.n_frames, time_base) {
            let t = tb.calc_time(n_frames);
            t.seconds * 1000 + (t.frac * 1000.0).round() as u64
        } else {
            0
        };

        let bitrate_kbps = if duration_ms > 0 && file_size > 0 {
            ((file_size as f64 * 8.0) / (duration_ms as f64 / 1000.0) / 1000.0).round() as u32
        } else {
            0
        };

        let decoder = symphonia::default::get_codecs()
            .make(cp, &DecoderOptions::default())
            .map_err(|e| format!("create decoder: {e}"))?;

        let info = TrackFormat {
            codec: codec_display_name(cp.codec, &ext),
            sample_rate,
            channels,
            bits_per_sample,
            duration_ms,
            bitrate_kbps,
        };

        Ok(Self {
            format_reader,
            decoder,
            track_id,
            info,
            time_base,
            frames_decoded: 0,
        })
    }

    pub fn position_ms(&self) -> u64 {
        if self.info.sample_rate == 0 {
            return 0;
        }
        (self.frames_decoded * 1000) / self.info.sample_rate as u64
    }

    pub fn seek(&mut self, position_ms: u64) -> Result<u64, String> {
        let seconds = position_ms / 1000;
        let frac = (position_ms % 1000) as f64 / 1000.0;
        let seeked = self
            .format_reader
            .seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time: Time::new(seconds, frac),
                    track_id: Some(self.track_id),
                },
            )
            .map_err(|e| format!("seek failed: {e}"))?;
        self.decoder.reset();
        let actual_ms = if let Some(tb) = self.time_base {
            let t = tb.calc_time(seeked.actual_ts);
            t.seconds * 1000 + (t.frac * 1000.0).round() as u64
        } else {
            position_ms
        };
        self.frames_decoded = (actual_ms * self.info.sample_rate as u64) / 1000;
        Ok(actual_ms)
    }

    /// Returns `Ok(Some(packet))`, `Ok(None)` on EOF, or `Err` on fatal decode failure.
    pub fn next_packet(&mut self) -> Result<Option<SamplePacket>, String> {
        loop {
            let packet = match self.format_reader.next_packet() {
                Ok(p) => p,
                Err(SymphoniaError::IoError(ref e))
                    if e.kind() == std::io::ErrorKind::UnexpectedEof =>
                {
                    return Ok(None);
                }
                Err(SymphoniaError::ResetRequired) => {
                    self.decoder.reset();
                    continue;
                }
                Err(e) => return Err(format!("read packet: {e}")),
            };

            if packet.track_id() != self.track_id {
                continue;
            }

            let decoded = match self.decoder.decode(&packet) {
                Ok(d) => d,
                Err(SymphoniaError::DecodeError(_)) => continue,
                Err(SymphoniaError::IoError(_)) => continue,
                Err(e) => return Err(format!("decode packet: {e}")),
            };

            let frames = decoded.frames();
            if frames == 0 {
                continue;
            }
            self.frames_decoded += frames as u64;
            return Ok(Some(interleave_buffer(decoded)));
        }
    }
}

fn interleave_buffer(buf: AudioBufferRef<'_>) -> SamplePacket {
    let ch = buf.spec().channels.count();
    let frames = buf.frames();
    match buf {
        AudioBufferRef::S16(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    out.push(b.chan(c)[f]);
                }
            }
            SamplePacket::I16(out)
        }
        AudioBufferRef::S24(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    // Symphonia S24 is signed 24-bit stored in low 24 bits of i32 -> left-shift 8 for WASAPI 24-in-32
                    out.push(b.chan(c)[f].inner() << 8);
                }
            }
            SamplePacket::I32(out)
        }
        AudioBufferRef::S32(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    out.push(b.chan(c)[f]);
                }
            }
            SamplePacket::I32(out)
        }
        AudioBufferRef::F32(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    out.push(b.chan(c)[f]);
                }
            }
            SamplePacket::F32(out)
        }
        AudioBufferRef::F64(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    out.push(b.chan(c)[f] as f32);
                }
            }
            SamplePacket::F32(out)
        }
        AudioBufferRef::U8(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    out.push(((b.chan(c)[f] as i16) - 128) << 8);
                }
            }
            SamplePacket::I16(out)
        }
        AudioBufferRef::U16(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    out.push((b.chan(c)[f] as i32 - 32768) as i16);
                }
            }
            SamplePacket::I16(out)
        }
        AudioBufferRef::U24(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    out.push((b.chan(c)[f].inner() as i32 - 0x0080_0000) << 8);
                }
            }
            SamplePacket::I32(out)
        }
        AudioBufferRef::U32(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    out.push((b.chan(c)[f] as i64 - 0x8000_0000) as i32);
                }
            }
            SamplePacket::I32(out)
        }
        AudioBufferRef::S8(b) => {
            let mut out = Vec::with_capacity(frames * ch);
            for f in 0..frames {
                for c in 0..ch {
                    out.push((b.chan(c)[f] as i16) << 8);
                }
            }
            SamplePacket::I16(out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_test_wav(path: &Path, sample_rate: u32, channels: u16, frames: u32) {
        let bits_per_sample: u16 = 16;
        let block_align = channels * (bits_per_sample / 8);
        let byte_rate = sample_rate * block_align as u32;
        let data_size = frames * block_align as u32;
        let mut f = File::create(path).expect("create temp wav");
        f.write_all(b"RIFF").unwrap();
        f.write_all(&(36 + data_size).to_le_bytes()).unwrap();
        f.write_all(b"WAVE").unwrap();
        f.write_all(b"fmt ").unwrap();
        f.write_all(&16u32.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap(); // PCM
        f.write_all(&channels.to_le_bytes()).unwrap();
        f.write_all(&sample_rate.to_le_bytes()).unwrap();
        f.write_all(&byte_rate.to_le_bytes()).unwrap();
        f.write_all(&block_align.to_le_bytes()).unwrap();
        f.write_all(&bits_per_sample.to_le_bytes()).unwrap();
        f.write_all(b"data").unwrap();
        f.write_all(&data_size.to_le_bytes()).unwrap();
        let samples = vec![0u8; data_size as usize];
        f.write_all(&samples).unwrap();
    }

    #[test]
    fn decode_and_seek_pcm_wav() {
        let temp_path = std::env::temp_dir().join(format!(
            "sonora_test_{}_{}.wav",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        write_test_wav(&temp_path, 44100, 2, 88200);
        let res = (|| {
            let mut dec = TrackDecoder::open(&temp_path)?;
            assert_eq!(dec.info.codec, "WAV");
            assert_eq!(dec.info.sample_rate, 44100);
            assert_eq!(dec.info.channels, 2);
            let pkt = dec.next_packet()?.expect("non-empty packet");
            assert!(pkt.total_samples() > 0);
            let pos = dec.seek(1000)?;
            assert!(pos <= 2000);
            Ok::<(), String>(())
        })();
        let _ = std::fs::remove_file(&temp_path);
        res.unwrap();
    }

    #[test]
    fn decode_optional_env_flac() {
        let Ok(raw_path) = std::env::var("SONORA_TEST_FLAC") else {
            return;
        };
        let path = Path::new(&raw_path);
        let mut dec = TrackDecoder::open(path).expect("should open SONORA_TEST_FLAC");
        assert_eq!(dec.info.codec, "FLAC");
        assert!(dec.info.sample_rate >= 44100);
        let pkt = dec.next_packet().expect("decode packet").expect("non-empty packet");
        assert!(pkt.total_samples() > 0);
    }
}
