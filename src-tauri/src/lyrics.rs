use crate::db::{Database, Track};
use lofty::prelude::*;
use lofty::probe::Probe;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    pub time_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsResult {
    pub track_id: String,
    pub lines: Vec<LyricLine>,
    pub plain_lyrics: Option<String>,
    pub synced: bool,
    pub source: String,
}

pub fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for raw_line in lrc.lines() {
        let mut rest = raw_line.trim();
        let mut timestamps = Vec::new();
        while rest.starts_with('[') {
            if let Some(end) = rest.find(']') {
                let tag = &rest[1..end];
                if let Some(ms) = parse_timestamp(tag) {
                    timestamps.push(ms);
                    rest = &rest[end + 1..];
                    continue;
                }
            }
            break;
        }
        let text = rest.trim().to_string();
        for ts in timestamps {
            lines.push(LyricLine {
                time_ms: ts,
                text: text.clone(),
            });
        }
    }
    lines.sort_by_key(|l| l.time_ms);
    lines
}

fn parse_timestamp(tag: &str) -> Option<u64> {
    let (min_s, sec_part) = tag.split_once(':')?;
    let mins: u64 = min_s.trim().parse().ok()?;
    let (sec_s, frac_s) = if let Some((s, f)) = sec_part.split_once('.') {
        (s, f)
    } else if let Some((s, f)) = sec_part.split_once(':') {
        (s, f)
    } else {
        (sec_part, "0")
    };
    let secs: u64 = sec_s.trim().parse().ok()?;
    if secs >= 60 {
        return None;
    }
    let frac_trim = frac_s.trim();
    let ms = match frac_trim.len() {
        0 => 0,
        1 => frac_trim.parse::<u64>().ok()? * 100,
        2 => frac_trim.parse::<u64>().ok()? * 10,
        _ => frac_trim[..3].parse::<u64>().ok()?,
    };
    Some(mins * 60_000 + secs * 1_000 + ms)
}

fn try_sidecar_lrc(track_path: &Path) -> Option<String> {
    let lrc_path: PathBuf = track_path.with_extension("lrc");
    if lrc_path.is_file() {
        std::fs::read_to_string(lrc_path).ok()
    } else {
        None
    }
}

fn try_embedded_lyrics(track_path: &Path) -> Option<String> {
    let tagged = Probe::open(track_path).ok()?.read().ok()?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag())?;
    let text = tag.get_string(&ItemKey::Lyrics)?.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrcLibResponse {
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
}

fn build_result(track_id: &str, synced_lrc: Option<String>, plain: Option<String>, source: &str) -> LyricsResult {
    let lines = synced_lrc.as_deref().map(parse_lrc).unwrap_or_default();
    let synced = !lines.is_empty();
    LyricsResult {
        track_id: track_id.to_string(),
        lines,
        plain_lyrics: plain,
        synced,
        source: source.to_string(),
    }
}

pub async fn fetch_lyrics(db: &Database, track: &Track) -> Result<LyricsResult, String> {
    let track_path = Path::new(&track.path);

    // 1. Local sidecar .lrc
    if let Some(lrc) = try_sidecar_lrc(track_path) {
        let res = build_result(&track.id, Some(lrc.clone()), None, "Local .lrc");
        let _ = db.save_cached_lyrics(&track.id, Some(&lrc), None, "Local .lrc");
        return Ok(res);
    }

    // 2. Embedded tag lyrics
    if let Some(emb) = try_embedded_lyrics(track_path) {
        let parsed = parse_lrc(&emb);
        let (synced_opt, plain_opt) = if !parsed.is_empty() {
            (Some(emb.clone()), None)
        } else {
            (None, Some(emb.clone()))
        };
        let _ = db.save_cached_lyrics(&track.id, synced_opt.as_deref(), plain_opt.as_deref(), "Embedded");
        return Ok(build_result(&track.id, synced_opt, plain_opt, "Embedded"));
    }

    // 3. SQLite cache
    if let Some(cached) = db.get_cached_lyrics(&track.id)? {
        return Ok(build_result(
            &track.id,
            cached.synced_lrc,
            cached.plain_lyrics,
            &cached.source,
        ));
    }

    // 4. Online LRCLIB lookup
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .user_agent("Sonora/0.1.0 (Windows Hi-Fi Player)")
        .build()
        .map_err(|e| format!("http client: {e}"))?;

    let duration_sec = (track.duration_ms / 1000).max(1);
    let exact = client
        .get("https://lrclib.net/api/get")
        .query(&[
            ("artist_name", track.artist.as_str()),
            ("track_name", track.title.as_str()),
            ("album_name", track.album.as_str()),
            ("duration", &duration_sec.to_string()),
        ])
        .send()
        .await;

    let mut found: Option<LrcLibResponse> = None;
    if let Ok(resp) = exact {
        if resp.status().is_success() {
            found = resp.json::<LrcLibResponse>().await.ok();
        }
    }

    if found.is_none() {
        let query = format!("{} {}", track.artist, track.title);
        if let Ok(resp) = client
            .get("https://lrclib.net/api/search")
            .query(&[("q", query.as_str())])
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(list) = resp.json::<Vec<LrcLibResponse>>().await {
                    found = list
                        .iter()
                        .find(|x| x.synced_lyrics.as_deref().is_some_and(|s| !s.trim().is_empty()))
                        .or_else(|| list.first())
                        .map(|x| LrcLibResponse {
                            synced_lyrics: x.synced_lyrics.clone(),
                            plain_lyrics: x.plain_lyrics.clone(),
                        });
                }
            }
        }
    }

    if let Some(data) = found {
        let synced_opt = data.synced_lyrics.filter(|s| !s.trim().is_empty());
        let plain_opt = data.plain_lyrics.filter(|s| !s.trim().is_empty());
        if synced_opt.is_some() || plain_opt.is_some() {
            let _ = db.save_cached_lyrics(
                &track.id,
                synced_opt.as_deref(),
                plain_opt.as_deref(),
                "LRCLIB",
            );
            return Ok(build_result(&track.id, synced_opt, plain_opt, "LRCLIB"));
        }
    }

    let _ = db.save_cached_lyrics(&track.id, None, None, "None");
    Ok(build_result(&track.id, None, None, "None"))
}

pub fn sha1_hex16(input: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(input);
    let out = hex::encode(h.finalize());
    out[..16].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_lrc_timestamps_and_sorting() {
        let sample = "\
[ar:Test Artist]
[ti:Test Song]
[00:12.50]First line
[01:02.123]Third line
[00:25.00][00:40.5]Repeated chorus
";
        let lines = parse_lrc(sample);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].time_ms, 12_500);
        assert_eq!(lines[0].text, "First line");
        assert_eq!(lines[1].time_ms, 25_000);
        assert_eq!(lines[1].text, "Repeated chorus");
        assert_eq!(lines[2].time_ms, 40_500);
        assert_eq!(lines[2].text, "Repeated chorus");
        assert_eq!(lines[3].time_ms, 62_123);
        assert_eq!(lines[3].text, "Third line");
    }
}
