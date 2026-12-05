use super::{AudioInfo, VideoInfo};
use serde::Deserialize;
use std::path::Path;
use std::process::Command;

#[derive(Deserialize)]
struct FfprobeOutput {
    #[serde(default)]
    streams: Vec<FfprobeStream>,
    format: Option<FfprobeFormat>,
}

#[derive(Deserialize)]
struct FfprobeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    r_frame_rate: Option<String>,
    duration: Option<String>,
    sample_rate: Option<String>,
}

#[derive(Deserialize)]
struct FfprobeFormat {
    duration: Option<String>,
}

/// Verifies that both `ffmpeg` and `ffprobe` are available on PATH.
pub fn check_ffmpeg_available() -> Result<(), String> {
    for bin in ["ffmpeg", "ffprobe"] {
        let status = Command::new(bin)
            .arg("-version")
            .output()
            .map_err(|e| format!("Failed to run `{bin}`: {e}. Please install FFmpeg."))?;
        if !status.status.success() {
            return Err(format!("`{bin} -version` exited with non-zero status."));
        }
    }
    Ok(())
}

fn run_ffprobe(path: &Path) -> Result<FfprobeOutput, String> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .output()
        .map_err(|e| format!("Failed to execute ffprobe: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("ffprobe failed: {stderr}"));
    }

    parse_ffprobe_json(&output.stdout)
}

fn parse_ffprobe_json(bytes: &[u8]) -> Result<FfprobeOutput, String> {
    serde_json::from_slice(bytes).map_err(|e| format!("Failed to parse ffprobe JSON: {e}"))
}

fn parse_fps(rate: Option<&str>) -> f64 {
    let Some(s) = rate else {
        return 30.0;
    };
    if let Some((num_s, den_s)) = s.split_once('/') {
        let num: f64 = num_s.parse().unwrap_or(30.0);
        let den: f64 = den_s.parse().unwrap_or(1.0);
        if den > 0.0 && num > 0.0 {
            return num / den;
        }
    }
    s.parse::<f64>().ok().filter(|&v| v > 0.0).unwrap_or(30.0)
}

fn parse_duration(stream_dur: Option<&str>, format_dur: Option<&str>) -> Option<f64> {
    stream_dur
        .and_then(|s| s.parse::<f64>().ok())
        .or_else(|| format_dur.and_then(|s| s.parse::<f64>().ok()))
        .filter(|&d| d > 0.0)
}

/// Probes a video file for dimensions, FPS, duration, and codec.
pub fn probe_video(path: &Path) -> Result<VideoInfo, String> {
    let parsed = run_ffprobe(path)?;
    let format_dur = parsed.format.as_ref().and_then(|f| f.duration.as_deref());

    let video_stream = parsed
        .streams
        .iter()
        .find(|s| s.codec_type.as_deref() == Some("video"))
        .ok_or_else(|| "No video stream found in file.".to_string())?;

    let width = video_stream
        .width
        .ok_or_else(|| "Missing video width.".to_string())?;
    let height = video_stream
        .height
        .ok_or_else(|| "Missing video height.".to_string())?;
    let duration = parse_duration(video_stream.duration.as_deref(), format_dur)
        .ok_or_else(|| "Could not determine video duration.".to_string())?;

    Ok(VideoInfo {
        path: path.to_path_buf(),
        width,
        height,
        fps: parse_fps(video_stream.r_frame_rate.as_deref()),
        duration,
        codec: video_stream
            .codec_name
            .clone()
            .unwrap_or_else(|| "unknown".to_string()),
    })
}

/// Probes an audio file for duration, codec, and sample rate.
pub fn probe_audio(path: &Path) -> Result<AudioInfo, String> {
    let parsed = run_ffprobe(path)?;
    let format_dur = parsed.format.as_ref().and_then(|f| f.duration.as_deref());

    let audio_stream = parsed
        .streams
        .iter()
        .find(|s| s.codec_type.as_deref() == Some("audio"))
        .ok_or_else(|| "No audio stream found in file.".to_string())?;

    let duration = parse_duration(audio_stream.duration.as_deref(), format_dur)
        .ok_or_else(|| "Could not determine audio duration.".to_string())?;

    let sample_rate = audio_stream
        .sample_rate
        .as_deref()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(44100);

    Ok(AudioInfo {
        path: path.to_path_buf(),
        duration,
        codec: audio_stream
            .codec_name
            .clone()
            .unwrap_or_else(|| "unknown".to_string()),
        sample_rate,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ffprobe_video_and_audio_json() {
        let json = br#"{
            "streams": [
                {
                    "codec_type": "video",
                    "codec_name": "h264",
                    "width": 1920,
                    "height": 1080,
                    "r_frame_rate": "30000/1001",
                    "duration": "12.5"
                }
            ],
            "format": { "duration": "12.5" }
        }"#;
        let parsed = parse_ffprobe_json(json).unwrap();
        assert_eq!(parsed.streams.len(), 1);
        let s = &parsed.streams[0];
        assert_eq!(s.width, Some(1920));
        assert_eq!(s.height, Some(1080));
        let fps = parse_fps(s.r_frame_rate.as_deref());
        assert!((fps - 29.97).abs() < 0.01);
    }
}
