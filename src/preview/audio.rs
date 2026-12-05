use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tempfile::NamedTempFile;

pub enum AudioLoadEvent {
    Ready(NamedTempFile),
    Error(String),
}

pub struct AudioPlayer {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    wav_file: Option<NamedTempFile>,
    load_rx: Option<mpsc::Receiver<AudioLoadEvent>>,
    pub is_loading: bool,
}

impl Default for AudioPlayer {
    fn default() -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };
        Self {
            _stream: stream,
            stream_handle: handle,
            sink: None,
            wav_file: None,
            load_rx: None,
            is_loading: false,
        }
    }
}

impl AudioPlayer {
    /// Decodes `path` to a temporary 44.1kHz stereo WAV in the background.
    pub fn load(&mut self, path: &Path) {
        self.stop();
        self.wav_file = None;
        self.is_loading = true;

        let (tx, rx) = mpsc::channel();
        self.load_rx = Some(rx);
        let src = path.to_path_buf();

        thread::spawn(move || {
            let tmp = match NamedTempFile::with_suffix(".wav") {
                Ok(f) => f,
                Err(e) => {
                    let _ = tx.send(AudioLoadEvent::Error(format!("Temp file error: {e}")));
                    return;
                }
            };

            let status = Command::new("ffmpeg")
                .args(["-y", "-v", "error", "-i"])
                .arg(&src)
                .args(["-ar", "44100", "-ac", "2", "-f", "wav"])
                .arg(tmp.path())
                .output();

            match status {
                Ok(out) if out.status.success() => {
                    let _ = tx.send(AudioLoadEvent::Ready(tmp));
                }
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr);
                    let _ = tx.send(AudioLoadEvent::Error(format!(
                        "Audio decode failed: {err}"
                    )));
                }
                Err(e) => {
                    let _ = tx.send(AudioLoadEvent::Error(format!(
                        "Failed to run ffmpeg: {e}"
                    )));
                }
            }
        });
    }

    /// Polls background audio decoding; returns `Some(Err)` if decoding failed.
    pub fn poll(&mut self) -> Option<Result<(), String>> {
        let rx = self.load_rx.as_ref()?;
        match rx.try_recv() {
            Ok(AudioLoadEvent::Ready(tmp)) => {
                self.wav_file = Some(tmp);
                self.is_loading = false;
                self.load_rx = None;
                Some(Ok(()))
            }
            Ok(AudioLoadEvent::Error(e)) => {
                self.is_loading = false;
                self.load_rx = None;
                Some(Err(e))
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.is_loading = false;
                self.load_rx = None;
                Some(Err("Audio decoder thread disconnected.".into()))
            }
        }
    }

    pub fn play_from(&mut self, secs: f64) {
        self.stop();
        let Some(handle) = &self.stream_handle else {
            return;
        };
        let Some(wav) = &self.wav_file else {
            return;
        };

        if let Ok(file) = File::open(wav.path()) {
            if let Ok(source) = Decoder::new(BufReader::new(file)) {
                if let Ok(sink) = Sink::try_new(handle) {
                    if secs > 0.01 {
                        let _ = sink.try_seek(Duration::from_secs_f64(secs));
                    }
                    sink.append(source);
                    sink.play();
                    self.sink = Some(sink);
                }
            }
        }
    }

    pub fn pause(&mut self) {
        if let Some(sink) = &self.sink {
            sink.pause();
        }
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
    }

    pub fn is_ready(&self) -> bool {
        self.wav_file.is_some()
    }
}

#[allow(dead_code)]
fn _unused(_p: PathBuf) {}
