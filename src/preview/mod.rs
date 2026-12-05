pub mod audio;
pub mod video;

use crate::media::time_map::map_video_time;
use crate::media::MatchMode;
use std::time::Instant;

/// Synchronizes audio playback clock with video frame lookup.
pub struct PreviewClock {
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
    last_tick: Option<Instant>,
}

impl Default for PreviewClock {
    fn default() -> Self {
        Self {
            playing: false,
            position: 0.0,
            duration: 0.0,
            last_tick: None,
        }
    }
}

impl PreviewClock {
    pub fn set_duration(&mut self, duration: f64) {
        self.duration = duration.max(0.0);
        if self.position > self.duration {
            self.position = 0.0;
        }
    }

    pub fn play(&mut self) {
        if self.duration <= 0.0 {
            return;
        }
        if self.position >= self.duration {
            self.position = 0.0;
        }
        self.playing = true;
        self.last_tick = Some(Instant::now());
    }

    pub fn pause(&mut self) {
        self.advance();
        self.playing = false;
        self.last_tick = None;
    }

    pub fn seek(&mut self, time: f64) {
        self.position = time.clamp(0.0, self.duration);
        if self.playing {
            self.last_tick = Some(Instant::now());
        }
    }

    /// Advances the clock if playing. Returns `true` if playback reached the end.
    pub fn advance(&mut self) -> bool {
        if !self.playing {
            return false;
        }
        let now = Instant::now();
        if let Some(prev) = self.last_tick {
            self.position += now.duration_since(prev).as_secs_f64();
        }
        self.last_tick = Some(now);

        if self.position >= self.duration {
            self.position = self.duration;
            self.playing = false;
            self.last_tick = None;
            return true;
        }
        false
    }

    pub fn current_video_time(&self, video_dur: f64, mode: MatchMode) -> f64 {
        map_video_time(self.position, video_dur, self.duration, mode)
    }
}
