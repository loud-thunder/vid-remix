pub mod export;
pub mod probe;
pub mod time_map;

use std::path::PathBuf;

/// How the video duration is matched to the audio duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchMode {
    /// Repeat the video from the beginning until the audio ends.
    Loop,
    /// Slow down or speed up the video to match the audio duration.
    TimeStretch,
    /// Alternate forward and reverse playback until the audio ends.
    PingPong,
}

impl MatchMode {
    pub fn label(self) -> &'static str {
        match self {
            MatchMode::Loop => "Loop / Repeat",
            MatchMode::TimeStretch => "Time-Stretch",
            MatchMode::PingPong => "Ping-Pong",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            MatchMode::Loop => "Repeats the video from the start and cuts cleanly at the audio end.",
            MatchMode::TimeStretch => "Scales video playback speed so it matches the audio duration.",
            MatchMode::PingPong => "Alternates forward and reverse playback for seamless looping.",
        }
    }
}

/// Output encoding quality preset for H.264 + AAC MP4 export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityPreset {
    Fast,
    Balanced,
    High,
}

impl QualityPreset {
    pub fn label(self) -> &'static str {
        match self {
            QualityPreset::Fast => "Fast",
            QualityPreset::Balanced => "Balanced",
            QualityPreset::High => "High",
        }
    }

    pub fn x264_preset(self) -> &'static str {
        match self {
            QualityPreset::Fast => "veryfast",
            QualityPreset::Balanced => "medium",
            QualityPreset::High => "slow",
        }
    }

    pub fn crf(self) -> &'static str {
        match self {
            QualityPreset::Fast => "28",
            QualityPreset::Balanced => "24",
            QualityPreset::High => "20",
        }
    }

    /// Quality value for `h264_videotoolbox` (`-q:v`, 1-100 where higher is better quality).
    pub fn videotoolbox_q(self) -> &'static str {
        match self {
            QualityPreset::Fast => "50",
            QualityPreset::Balanced => "65",
            QualityPreset::High => "75",
        }
    }

    /// Constant quality value for `h264_nvenc` (`-cq`), `h264_qsv` (`-global_quality`), or `h264_vaapi` (`-qp`).
    pub fn hw_qp(self) -> &'static str {
        match self {
            QualityPreset::Fast => "28",
            QualityPreset::Balanced => "24",
            QualityPreset::High => "20",
        }
    }
}

/// Supported hardware-accelerated H.264 encoders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwareEncoder {
    VideoToolbox,
    Nvenc,
    Qsv,
    Vaapi,
}

impl HardwareEncoder {
    pub fn ffmpeg_name(self) -> &'static str {
        match self {
            HardwareEncoder::VideoToolbox => "h264_videotoolbox",
            HardwareEncoder::Nvenc => "h264_nvenc",
            HardwareEncoder::Qsv => "h264_qsv",
            HardwareEncoder::Vaapi => "h264_vaapi",
        }
    }
}

/// Selected H.264 video encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoEncoder {
    Hardware(HardwareEncoder),
    Software,
}

impl VideoEncoder {
    pub fn ffmpeg_name(self) -> &'static str {
        match self {
            VideoEncoder::Hardware(hw) => hw.ffmpeg_name(),
            VideoEncoder::Software => "libx264",
        }
    }
}

/// Detects the best available hardware H.264 encoder from `ffmpeg -encoders` (cached).
pub fn detect_hardware_encoder() -> Option<HardwareEncoder> {
    static DETECTED: std::sync::OnceLock<Option<HardwareEncoder>> = std::sync::OnceLock::new();
    *DETECTED.get_or_init(|| {
        let output = std::process::Command::new("ffmpeg")
            .args(["-hide_banner", "-encoders"])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let candidates = if cfg!(target_os = "macos") {
            &[HardwareEncoder::VideoToolbox][..]
        } else {
            &[
                HardwareEncoder::Nvenc,
                HardwareEncoder::Qsv,
                HardwareEncoder::Vaapi,
            ][..]
        };
        candidates
            .iter()
            .copied()
            .find(|hw| stdout.contains(hw.ffmpeg_name()))
    })
}

/// Metadata for a loaded video file.
#[derive(Debug, Clone)]
pub struct VideoInfo {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub duration: f64,
    pub codec: String,
}

/// Metadata for a loaded audio file.
#[derive(Debug, Clone)]
pub struct AudioInfo {
    pub path: PathBuf,
    pub duration: f64,
    pub codec: String,
    pub sample_rate: u32,
}
