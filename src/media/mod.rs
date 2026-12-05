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
            QualityPreset::Fast => "23",
            QualityPreset::Balanced => "18",
            QualityPreset::High => "15",
        }
    }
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
