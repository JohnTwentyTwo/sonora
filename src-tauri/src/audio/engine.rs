use crate::audio::decoder::{SamplePacket, TrackDecoder};
use crate::db::Track;
use crossbeam_channel::{unbounded, Receiver, Sender};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use wasapi::{
    get_default_device, initialize_mta, AudioClient, AudioRenderClient, Device, DeviceCollection,
    Direction, Handle, SampleType, ShareMode, WaveFormat,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackStatus {
    pub is_playing: bool,
    pub is_paused: bool,
    pub track_id: Option<String>,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub volume: f32,
    pub bit_perfect_lock: bool,
    pub requested_exclusive: bool,
    pub actual_mode: String,
    pub fallback_reason: Option<String>,
    pub device_name: String,
    pub device_id: Option<String>,
    pub source_codec: String,
    pub source_bits: u16,
    pub source_sample_rate: u32,
    pub source_bitrate_kbps: u32,
    pub output_bits: u16,
    pub output_sample_rate: u32,
    pub is_bit_perfect: bool,
    pub error: Option<String>,
}

impl Default for PlaybackStatus {
    fn default() -> Self {
        Self {
            is_playing: false,
            is_paused: false,
            track_id: None,
            position_ms: 0,
            duration_ms: 0,
            volume: 0.85,
            bit_perfect_lock: false,
            requested_exclusive: false,
            actual_mode: "WASAPI Shared".into(),
            fallback_reason: None,
            device_name: "System Default".into(),
            device_id: None,
            source_codec: String::new(),
            source_bits: 0,
            source_sample_rate: 0,
            source_bitrate_kbps: 0,
            output_bits: 0,
            output_sample_rate: 0,
            is_bit_perfect: false,
            error: None,
        }
    }
}

enum EngineCmd {
    PlayTrack {
        track: Track,
        next_track: Option<Track>,
    },
    SetNextTrack(Option<Track>),
    Pause,
    Resume,
    Stop,
    Seek(u64),
    SetVolume(f32),
    SetOutputConfig {
        device_id: Option<String>,
        exclusive: bool,
        bit_perfect_lock: bool,
    },
    ListDevices(Sender<Vec<OutputDeviceInfo>>),
}

struct ActiveStream {
    audio_client: AudioClient,
    render_client: AudioRenderClient,
    event_handle: Handle,
    _wave_format: WaveFormat,
    sample_type: SampleType,
    store_bits: u16,
    valid_bits: u16,
    channels: usize,
    sample_rate: u32,
    output_sample_rate: u32,
    bytes_per_frame: usize,
    actual_mode: String,
    fallback_reason: Option<String>,
    is_exclusive: bool,
    device_name: String,
    started: bool,
}

impl ActiveStream {
    fn start(&mut self) {
        if !self.started {
            if self.audio_client.start_stream().is_ok() {
                self.started = true;
            }
        }
    }

    fn stop(&mut self) {
        if self.started {
            let _ = self.audio_client.stop_stream();
            self.started = false;
        }
    }
}

impl Drop for ActiveStream {
    fn drop(&mut self) {
        self.stop();
    }
}

pub struct AudioEngine {
    tx: Sender<EngineCmd>,
    status: Arc<Mutex<PlaybackStatus>>,
}

impl AudioEngine {
    pub fn spawn(
        app: AppHandle,
        initial_device_id: Option<String>,
        initial_exclusive: bool,
        initial_lock: bool,
        initial_volume: f32,
    ) -> Self {
        let (tx, rx) = unbounded::<EngineCmd>();
        let status = Arc::new(Mutex::new(PlaybackStatus {
            device_id: initial_device_id.clone(),
            requested_exclusive: initial_exclusive,
            bit_perfect_lock: initial_lock,
            volume: initial_volume.clamp(0.0, 1.0),
            ..Default::default()
        }));
        let status_bg = Arc::clone(&status);

        thread::Builder::new()
            .name("sonora-audio-wasapi".into())
            .spawn(move || {
                let _ = initialize_mta();
                let mut runner = EngineRunner {
                    app,
                    rx,
                    status: status_bg,
                    device_id: initial_device_id,
                    requested_exclusive: initial_exclusive,
                    bit_perfect_lock: initial_lock,
                    volume: initial_volume.clamp(0.0, 1.0),
                    current_track: None,
                    current_decoder: None,
                    next_track: None,
                    next_decoder: None,
                    pending_packet: None,
                    pending_frame_offset: 0,
                    stream: None,
                    is_playing: false,
                    is_paused: false,
                    last_emit: Instant::now() - Duration::from_secs(1),
                    frame_scratch: Vec::with_capacity(16384),
                };
                runner.run();
            })
            .expect("spawn audio engine thread");

        Self { tx, status }
    }

    pub fn play_track(&self, track: Track, next_track: Option<Track>) {
        let _ = self.tx.send(EngineCmd::PlayTrack { track, next_track });
    }

    pub fn set_next_track(&self, next_track: Option<Track>) {
        let _ = self.tx.send(EngineCmd::SetNextTrack(next_track));
    }

    pub fn pause(&self) {
        let _ = self.tx.send(EngineCmd::Pause);
    }

    pub fn resume(&self) {
        let _ = self.tx.send(EngineCmd::Resume);
    }

    pub fn stop(&self) {
        let _ = self.tx.send(EngineCmd::Stop);
    }

    pub fn seek(&self, position_ms: u64) {
        let _ = self.tx.send(EngineCmd::Seek(position_ms));
    }

    pub fn set_volume(&self, volume: f32) {
        let _ = self.tx.send(EngineCmd::SetVolume(volume.clamp(0.0, 1.0)));
    }

    pub fn set_output_config(
        &self,
        device_id: Option<String>,
        exclusive: bool,
        bit_perfect_lock: bool,
    ) {
        let _ = self.tx.send(EngineCmd::SetOutputConfig {
            device_id,
            exclusive,
            bit_perfect_lock,
        });
    }

    pub fn list_devices(&self) -> Vec<OutputDeviceInfo> {
        let (rtx, rrx) = unbounded();
        if self.tx.send(EngineCmd::ListDevices(rtx)).is_err() {
            return vec![];
        }
        rrx.recv_timeout(Duration::from_secs(3)).unwrap_or_default()
    }

    pub fn status(&self) -> PlaybackStatus {
        self.status.lock().clone()
    }
}

struct EngineRunner {
    app: AppHandle,
    rx: Receiver<EngineCmd>,
    status: Arc<Mutex<PlaybackStatus>>,
    device_id: Option<String>,
    requested_exclusive: bool,
    bit_perfect_lock: bool,
    volume: f32,
    current_track: Option<Track>,
    current_decoder: Option<TrackDecoder>,
    next_track: Option<Track>,
    next_decoder: Option<TrackDecoder>,
    pending_packet: Option<SamplePacket>,
    pending_frame_offset: usize,
    stream: Option<ActiveStream>,
    is_playing: bool,
    is_paused: bool,
    last_emit: Instant,
    frame_scratch: Vec<u8>,
}

impl EngineRunner {
    fn run(&mut self) {
        loop {
            if !self.is_playing || self.is_paused || self.stream.is_none() {
                match self.rx.recv() {
                    Ok(cmd) => self.handle_cmd(cmd),
                    Err(_) => break,
                }
                continue;
            }

            // Drain any pending commands without blocking audio render
            while let Ok(cmd) = self.rx.try_recv() {
                self.handle_cmd(cmd);
            }
            if !self.is_playing || self.is_paused {
                continue;
            }

            // Wait for WASAPI render event
            let wait_res = if let Some(st) = &self.stream {
                st.event_handle.wait_for_event(50)
            } else {
                continue;
            };

            if wait_res.is_ok() {
                self.fill_audio_buffer();
            }

            // Pre-open next track decoder within 8 seconds of EOF for smooth gapless handoff
            if self.next_decoder.is_none() {
                if let (Some(dec), Some(nt)) = (&self.current_decoder, &self.next_track) {
                    let rem = dec.info.duration_ms.saturating_sub(dec.position_ms());
                    if rem <= 8000 {
                        if let Ok(nd) = TrackDecoder::open(Path::new(&nt.path)) {
                            self.next_decoder = Some(nd);
                        }
                    }
                }
            }

            if self.last_emit.elapsed() >= Duration::from_millis(220) {
                self.emit_status(false);
            }
        }
    }

    fn handle_cmd(&mut self, cmd: EngineCmd) {
        match cmd {
            EngineCmd::PlayTrack { track, next_track } => {
                self.load_and_play(track, next_track);
            }
            EngineCmd::SetNextTrack(next_track) => {
                let same = self
                    .next_track
                    .as_ref()
                    .map(|t| t.id.as_str())
                    == next_track.as_ref().map(|t| t.id.as_str());
                if !same {
                    self.next_decoder = None;
                }
                self.next_track = next_track;
            }
            EngineCmd::Pause => {
                if self.is_playing && !self.is_paused {
                    self.is_paused = true;
                    if let Some(st) = &mut self.stream {
                        st.stop();
                    }
                    self.emit_status(true);
                }
            }
            EngineCmd::Resume => {
                if self.is_playing && self.is_paused {
                    self.is_paused = false;
                    if let Some(st) = &mut self.stream {
                        st.start();
                    }
                    self.emit_status(true);
                }
            }
            EngineCmd::Stop => {
                self.is_playing = false;
                self.is_paused = false;
                self.current_decoder = None;
                self.current_track = None;
                self.pending_packet = None;
                self.pending_frame_offset = 0;
                self.stream = None;
                self.emit_status(true);
            }
            EngineCmd::Seek(ms) => {
                if let Some(dec) = &mut self.current_decoder {
                    let _ = dec.seek(ms);
                    self.pending_packet = None;
                    self.pending_frame_offset = 0;
                    self.emit_status(true);
                }
            }
            EngineCmd::SetVolume(v) => {
                self.volume = v.clamp(0.0, 1.0);
                self.emit_status(true);
            }
            EngineCmd::SetOutputConfig {
                device_id,
                exclusive,
                bit_perfect_lock,
            } => {
                let needs_reopen =
                    device_id != self.device_id || exclusive != self.requested_exclusive;
                self.device_id = device_id;
                self.requested_exclusive = exclusive;
                self.bit_perfect_lock = bit_perfect_lock;

                if needs_reopen && self.is_playing {
                    if let Some(dec) = &self.current_decoder {
                        let sr = dec.info.sample_rate;
                        let ch = dec.info.channels;
                        let bits = dec.info.bits_per_sample;
                        self.stream = None;
                        match open_wasapi_stream(
                            self.device_id.as_deref(),
                            self.requested_exclusive,
                            sr,
                            ch,
                            bits,
                        ) {
                            Ok(mut new_stream) => {
                                if !self.is_paused {
                                    new_stream.start();
                                }
                                self.stream = Some(new_stream);
                            }
                            Err(e) => {
                                self.is_playing = false;
                                self.is_paused = false;
                                self.status.lock().error = Some(e);
                            }
                        }
                    }
                }
                self.emit_status(true);
            }
            EngineCmd::ListDevices(reply) => {
                let _ = reply.send(enumerate_render_devices());
            }
        }
    }

    fn load_and_play(&mut self, track: Track, next_track: Option<Track>) {
        self.pending_packet = None;
        self.pending_frame_offset = 0;
        self.next_track = next_track;
        self.next_decoder = None;

        let dec = match TrackDecoder::open(Path::new(&track.path)) {
            Ok(d) => d,
            Err(e) => {
                let mut st = self.status.lock();
                st.error = Some(format!("Cannot decode {}: {e}", track.title));
                st.is_playing = false;
                st.is_paused = false;
                drop(st);
                self.emit_status(true);
                return;
            }
        };

        let needs_new_stream = match &self.stream {
            Some(s) => {
                s.is_exclusive != self.requested_exclusive
                    || s.sample_rate != dec.info.sample_rate
                    || s.channels != dec.info.channels as usize
            }
            None => true,
        };

        if needs_new_stream {
            self.stream = None;
            match open_wasapi_stream(
                self.device_id.as_deref(),
                self.requested_exclusive,
                dec.info.sample_rate,
                dec.info.channels,
                dec.info.bits_per_sample,
            ) {
                Ok(s) => self.stream = Some(s),
                Err(e) => {
                    let mut st = self.status.lock();
                    st.error = Some(e);
                    st.is_playing = false;
                    st.is_paused = false;
                    drop(st);
                    self.emit_status(true);
                    return;
                }
            }
        }

        self.current_track = Some(track);
        self.current_decoder = Some(dec);
        self.is_playing = true;
        self.is_paused = false;
        self.status.lock().error = None;

        if let Some(s) = &mut self.stream {
            s.start();
        }
        self.emit_status(true);
    }

    fn fill_audio_buffer(&mut self) {
        let (avail_frames, channels, store_bits, sample_type, bytes_per_frame, stream_sr) =
            match &self.stream {
                Some(s) => match s.audio_client.get_available_space_in_frames() {
                    Ok(avail) if avail > 0 => (
                        avail as usize,
                        s.channels,
                        s.store_bits,
                        s.sample_type,
                        s.bytes_per_frame,
                        s.sample_rate,
                    ),
                    _ => return,
                },
                None => return,
            };

        let bytes_needed = avail_frames * bytes_per_frame;
        self.frame_scratch.clear();
        self.frame_scratch.resize(bytes_needed, 0u8);

        let unity_gain = self.bit_perfect_lock || self.volume >= 0.999;
        // Perceptual cubic curve feels natural on linear sliders
        let gain: f64 = if unity_gain {
            1.0
        } else {
            (self.volume as f64).powi(2)
        };

        let mut frames_written = 0usize;
        let mut hit_eof = false;
        let mut gapless_swapped_id: Option<String> = None;

        while frames_written < avail_frames {
            if self.pending_packet.is_none() {
                let next_pkt = match &mut self.current_decoder {
                    Some(dec) => dec.next_packet(),
                    None => Ok(None),
                };

                match next_pkt {
                    Ok(Some(pkt)) => {
                        self.pending_packet = Some(pkt);
                        self.pending_frame_offset = 0;
                    }
                    Ok(None) => {
                        // Try gapless handoff when next track matches current output format
                        let can_gapless = if let (Some(nt), Some(cur_dec)) =
                            (&self.next_track, &self.current_decoder)
                        {
                            if self.next_decoder.is_none() {
                                if let Ok(nd) = TrackDecoder::open(Path::new(&nt.path)) {
                                    self.next_decoder = Some(nd);
                                }
                            }
                            self.next_decoder.as_ref().is_some_and(|nd| {
                                nd.info.channels == cur_dec.info.channels
                                    && nd.info.sample_rate == cur_dec.info.sample_rate
                                    && nd.info.sample_rate == stream_sr
                            })
                        } else {
                            false
                        };

                        if can_gapless {
                            let new_track = self.next_track.take();
                            self.current_decoder = self.next_decoder.take();
                            if let Some(nt) = new_track {
                                gapless_swapped_id = Some(nt.id.clone());
                                self.current_track = Some(nt);
                            }
                            continue;
                        }

                        hit_eof = true;
                        break;
                    }
                    Err(_) => {
                        hit_eof = true;
                        break;
                    }
                }
            }

            let Some(pkt) = &self.pending_packet else {
                break;
            };
            let pkt_frames = pkt.total_samples() / channels.max(1);
            let avail_in_pkt = pkt_frames.saturating_sub(self.pending_frame_offset);
            let take_frames = avail_in_pkt.min(avail_frames - frames_written);
            let mut byte_pos = frames_written * bytes_per_frame;

            for f in 0..take_frames {
                let base_idx = (self.pending_frame_offset + f) * channels;
                for c in 0..channels {
                    let sidx = base_idx + c;
                    match (sample_type, store_bits) {
                        (SampleType::Int, 16) => {
                            let s = if unity_gain {
                                pkt.sample_i16(sidx)
                            } else {
                                (pkt.sample_i16(sidx) as f64 * gain)
                                    .clamp(-32768.0, 32767.0)
                                    .round() as i16
                            };
                            let b = s.to_le_bytes();
                            self.frame_scratch[byte_pos..byte_pos + 2].copy_from_slice(&b);
                            byte_pos += 2;
                        }
                        (SampleType::Int, 24) => {
                            let s32 = if unity_gain {
                                pkt.sample_i32(sidx)
                            } else {
                                (pkt.sample_i32(sidx) as f64 * gain)
                                    .clamp(-2147483648.0, 2147483647.0)
                                    .round() as i32
                            };
                            let b = (s32 >> 8).to_le_bytes();
                            self.frame_scratch[byte_pos..byte_pos + 3].copy_from_slice(&b[..3]);
                            byte_pos += 3;
                        }
                        (SampleType::Int, 32) => {
                            let s = if unity_gain {
                                pkt.sample_i32(sidx)
                            } else {
                                (pkt.sample_i32(sidx) as f64 * gain)
                                    .clamp(-2147483648.0, 2147483647.0)
                                    .round() as i32
                            };
                            let b = s.to_le_bytes();
                            self.frame_scratch[byte_pos..byte_pos + 4].copy_from_slice(&b);
                            byte_pos += 4;
                        }
                        _ => {
                            // 32-bit float (default WASAPI Shared)
                            let s = if unity_gain {
                                pkt.sample_f32(sidx)
                            } else {
                                (pkt.sample_f32(sidx) as f64 * gain) as f32
                            };
                            let b = s.to_le_bytes();
                            self.frame_scratch[byte_pos..byte_pos + 4].copy_from_slice(&b);
                            byte_pos += 4;
                        }
                    }
                }
            }

            frames_written += take_frames;
            self.pending_frame_offset += take_frames;
            if self.pending_frame_offset >= pkt_frames {
                self.pending_packet = None;
                self.pending_frame_offset = 0;
            }
        }

        if let Some(s) = &self.stream {
            let _ = s
                .render_client
                .write_to_device(avail_frames, &self.frame_scratch, None);
        }

        if let Some(new_id) = gapless_swapped_id {
            let _ = self.app.emit("audio:gapless-advanced", new_id);
            self.emit_status(true);
        }

        if hit_eof {
            let finished_id = self.current_track.as_ref().map(|t| t.id.clone()).unwrap_or_default();
            if let Some(nt) = self.next_track.take() {
                self.load_and_play(nt, None);
                let _ = self.app.emit("audio:track-ended", finished_id);
            } else {
                self.is_playing = false;
                self.is_paused = false;
                self.current_decoder = None;
                if let Some(s) = &mut self.stream {
                    s.stop();
                }
                self.emit_status(true);
                let _ = self.app.emit("audio:track-ended", finished_id);
            }
        }
    }

    fn emit_status(&mut self, force: bool) {
        if !force && self.last_emit.elapsed() < Duration::from_millis(200) {
            return;
        }
        self.last_emit = Instant::now();

        let (src_codec, src_bits, src_sr, src_br, pos_ms, dur_ms) = match &self.current_decoder {
            Some(d) => (
                d.info.codec.clone(),
                d.info.bits_per_sample,
                d.info.sample_rate,
                d.info.bitrate_kbps,
                d.position_ms(),
                d.info.duration_ms,
            ),
            None => (String::new(), 0, 0, 0, 0, 0),
        };

        let (actual_mode, fallback_reason, device_name, out_bits, out_sr, is_excl) =
            match &self.stream {
                Some(s) => (
                    s.actual_mode.clone(),
                    s.fallback_reason.clone(),
                    s.device_name.clone(),
                    s.valid_bits,
                    s.output_sample_rate,
                    s.is_exclusive,
                ),
                None => (
                    if self.requested_exclusive {
                        "WASAPI Exclusive (Idle)".into()
                    } else {
                        "WASAPI Shared".into()
                    },
                    None,
                    resolve_device_name(self.device_id.as_deref()),
                    0,
                    0,
                    false,
                ),
            };

        let unity = self.bit_perfect_lock || self.volume >= 0.999;
        let is_bit_perfect = self.is_playing && is_excl && out_sr == src_sr && out_sr > 0 && unity;

        let mut st = self.status.lock();
        st.is_playing = self.is_playing;
        st.is_paused = self.is_paused;
        st.track_id = self.current_track.as_ref().map(|t| t.id.clone());
        st.position_ms = pos_ms;
        st.duration_ms = if dur_ms > 0 {
            dur_ms
        } else {
            self.current_track
                .as_ref()
                .map(|t| t.duration_ms as u64)
                .unwrap_or(0)
        };
        st.volume = self.volume;
        st.bit_perfect_lock = self.bit_perfect_lock;
        st.requested_exclusive = self.requested_exclusive;
        st.actual_mode = actual_mode;
        st.fallback_reason = fallback_reason;
        st.device_name = device_name;
        st.device_id = self.device_id.clone();
        st.source_codec = src_codec;
        st.source_bits = src_bits;
        st.source_sample_rate = src_sr;
        st.source_bitrate_kbps = src_br;
        st.output_bits = out_bits;
        st.output_sample_rate = out_sr;
        st.is_bit_perfect = is_bit_perfect;
        let snapshot = st.clone();
        drop(st);

        let _ = self.app.emit("audio:state", snapshot);
    }
}

fn enumerate_render_devices() -> Vec<OutputDeviceInfo> {
    let default_id = get_default_device(&Direction::Render)
        .ok()
        .and_then(|d| d.get_id().ok());
    let mut list = Vec::new();
    if let Ok(col) = DeviceCollection::new(&Direction::Render) {
        if let Ok(count) = col.get_nbr_devices() {
            for i in 0..count {
                if let Ok(dev) = col.get_device_at_index(i) {
                    let id = dev.get_id().unwrap_or_default();
                    let name = dev.get_friendlyname().unwrap_or_else(|_| "Audio Device".into());
                    let is_default = default_id.as_deref() == Some(id.as_str());
                    list.push(OutputDeviceInfo {
                        id,
                        name,
                        is_default,
                    });
                }
            }
        }
    }
    list
}

fn find_device(device_id: Option<&str>) -> Result<Device, String> {
    if let Some(target) = device_id.filter(|s| !s.is_empty()) {
        if let Ok(col) = DeviceCollection::new(&Direction::Render) {
            if let Ok(count) = col.get_nbr_devices() {
                for i in 0..count {
                    if let Ok(dev) = col.get_device_at_index(i) {
                        if dev.get_id().ok().as_deref() == Some(target) {
                            return Ok(dev);
                        }
                    }
                }
            }
        }
    }
    get_default_device(&Direction::Render).map_err(|e| format!("No default output device: {e}"))
}

fn resolve_device_name(device_id: Option<&str>) -> String {
    find_device(device_id)
        .ok()
        .and_then(|d| d.get_friendlyname().ok())
        .unwrap_or_else(|| "System Default".into())
}

fn exclusive_candidates(bits: u16, sample_rate: u32, channels: u16) -> Vec<WaveFormat> {
    let ch = channels.max(1) as usize;
    let sr = sample_rate as usize;
    let specs: &[(usize, usize, SampleType)] = match bits {
        0..=16 => &[
            (16, 16, SampleType::Int),
            (32, 16, SampleType::Int),
            (32, 24, SampleType::Int),
            (32, 32, SampleType::Float),
        ],
        17..=24 => &[
            (32, 24, SampleType::Int),
            (24, 24, SampleType::Int),
            (32, 32, SampleType::Int),
            (32, 32, SampleType::Float),
        ],
        _ => &[
            (32, 32, SampleType::Int),
            (32, 32, SampleType::Float),
        ],
    };
    specs
        .iter()
        .map(|(store, valid, st)| WaveFormat::new(*store, *valid, st, sr, ch, None))
        .collect()
}

fn try_open_exclusive(
    device: &Device,
    sample_rate: u32,
    channels: u16,
    bits: u16,
) -> Result<ActiveStream, String> {
    let device_name = device
        .get_friendlyname()
        .unwrap_or_else(|_| "Audio Device".into());
    let mut last_err = String::from("No supported exclusive format found");

    for cand in exclusive_candidates(bits, sample_rate, channels) {
        let mut client = device
            .get_iaudioclient()
            .map_err(|e| format!("activate IAudioClient: {e}"))?;
        let wf = match client.is_supported_exclusive_with_quirks(&cand) {
            Ok(w) => w,
            Err(e) => {
                last_err = format!("{e}");
                continue;
            }
        };
        let (def_period, _min_period) = client.get_periods().unwrap_or((100_000, 30_000));
        let period = def_period.max(100_000);
        if let Err(e) = client.initialize_client(
            &wf,
            period,
            &Direction::Render,
            &ShareMode::Exclusive,
            false,
        ) {
            last_err = format!("{e}");
            continue;
        }
        let event_handle = match client.set_get_eventhandle() {
            Ok(h) => h,
            Err(e) => {
                last_err = format!("{e}");
                continue;
            }
        };
        let render_client = match client.get_audiorenderclient() {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("{e}");
                continue;
            }
        };
        let sample_type = wf.get_subformat().unwrap_or(SampleType::Int);
        let store_bits = wf.get_bitspersample();
        let valid_bits = wf.get_validbitspersample();
        let out_ch = wf.get_nchannels() as usize;
        let out_sr = wf.get_samplespersec();
        let bpf = wf.get_blockalign() as usize;
        return Ok(ActiveStream {
            audio_client: client,
            render_client,
            event_handle,
            _wave_format: wf,
            sample_type,
            store_bits,
            valid_bits,
            channels: out_ch,
            sample_rate: out_sr,
            output_sample_rate: out_sr,
            bytes_per_frame: bpf,
            actual_mode: "WASAPI Exclusive".into(),
            fallback_reason: None,
            is_exclusive: true,
            device_name,
            started: false,
        });
    }
    Err(last_err)
}

fn try_open_shared(
    device: &Device,
    sample_rate: u32,
    channels: u16,
    fallback_reason: Option<String>,
) -> Result<ActiveStream, String> {
    let device_name = device
        .get_friendlyname()
        .unwrap_or_else(|_| "Audio Device".into());
    let mut client = device
        .get_iaudioclient()
        .map_err(|e| format!("activate IAudioClient: {e}"))?;
    let mix_sr = client
        .get_mixformat()
        .map(|m| m.get_samplespersec())
        .unwrap_or(sample_rate);
    let wf = WaveFormat::new(
        32,
        32,
        &SampleType::Float,
        sample_rate as usize,
        channels.max(1) as usize,
        None,
    );
    let (def_period, _) = client.get_periods().unwrap_or((100_000, 30_000));
    let buffer_hns = (def_period * 4).max(300_000);
    client
        .initialize_client(&wf, buffer_hns, &Direction::Render, &ShareMode::Shared, true)
        .map_err(|e| format!("init shared stream: {e}"))?;
    let event_handle = client
        .set_get_eventhandle()
        .map_err(|e| format!("event handle: {e}"))?;
    let render_client = client
        .get_audiorenderclient()
        .map_err(|e| format!("render client: {e}"))?;
    let sample_type = wf.get_subformat().unwrap_or(SampleType::Float);
    let store_bits = wf.get_bitspersample();
    let valid_bits = wf.get_validbitspersample();
    let out_ch = wf.get_nchannels() as usize;
    let in_sr = wf.get_samplespersec();
    let bpf = wf.get_blockalign() as usize;

    let actual_mode = if fallback_reason.is_some() {
        "WASAPI Shared (Fallback)".into()
    } else {
        "WASAPI Shared".into()
    };

    Ok(ActiveStream {
        audio_client: client,
        render_client,
        event_handle,
        _wave_format: wf,
        sample_type,
        store_bits,
        valid_bits,
        channels: out_ch,
        sample_rate: in_sr,
        output_sample_rate: mix_sr,
        bytes_per_frame: bpf,
        actual_mode,
        fallback_reason,
        is_exclusive: false,
        device_name,
        started: false,
    })
}

fn open_wasapi_stream(
    device_id: Option<&str>,
    requested_exclusive: bool,
    sample_rate: u32,
    channels: u16,
    bits: u16,
) -> Result<ActiveStream, String> {
    let device = find_device(device_id)?;
    if requested_exclusive {
        match try_open_exclusive(&device, sample_rate, channels, bits) {
            Ok(s) => return Ok(s),
            Err(reason) => {
                return try_open_shared(
                    &device,
                    sample_rate,
                    channels,
                    Some(format!("Exclusive unavailable: {reason}")),
                );
            }
        }
    }
    try_open_shared(&device, sample_rate, channels, None)
}
