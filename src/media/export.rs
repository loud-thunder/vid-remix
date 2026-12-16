use super::time_map::build_ffmpeg_args;
use super::{MatchMode, QualityPreset, VideoEncoder};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;

#[derive(Debug, Clone)]
pub enum ExportEvent {
    Progress(f32),
    Done(PathBuf),
    Error(String),
    Cancelled,
}

pub struct ExportHandle {
    pub rx: mpsc::Receiver<ExportEvent>,
    cancelled: Arc<AtomicBool>,
}

impl ExportHandle {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

/// Starts an asynchronous FFmpeg export on a background thread.
#[allow(clippy::too_many_arguments)]
pub fn start_export(
    video_path: PathBuf,
    audio_path: PathBuf,
    output_path: PathBuf,
    video_dur: f64,
    audio_dur: f64,
    video_fps: f64,
    mode: MatchMode,
    preset: QualityPreset,
    encoder: VideoEncoder,
) -> ExportHandle {
    let (tx, rx) = mpsc::channel();
    let cancelled = Arc::new(AtomicBool::new(false));
    let cancel_flag = Arc::clone(&cancelled);

    thread::spawn(move || {
        let args = build_ffmpeg_args(
            &video_path,
            &audio_path,
            &output_path,
            video_dur,
            audio_dur,
            video_fps,
            mode,
            preset,
            encoder,
        );

        let mut child: Child = match Command::new("ffmpeg")
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                let _ = tx.send(ExportEvent::Error(format!("Failed to start ffmpeg: {e}")));
                return;
            }
        };

        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                if cancel_flag.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_file(&output_path);
                    let _ = tx.send(ExportEvent::Cancelled);
                    return;
                }
                if let Some(us_str) = line.strip_prefix("out_time_us=") {
                    if let Ok(us) = us_str.trim().parse::<f64>() {
                        let secs = us / 1_000_000.0;
                        let frac = (secs / audio_dur.max(0.001)).clamp(0.0, 1.0) as f32;
                        let _ = tx.send(ExportEvent::Progress(frac));
                    }
                }
            }
        }

        match child.wait_with_output() {
            Ok(out) if out.status.success() => {
                let _ = tx.send(ExportEvent::Progress(1.0));
                let _ = tx.send(ExportEvent::Done(output_path));
            }
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr);
                let tail: String = stderr
                    .lines()
                    .rev()
                    .take(5)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<Vec<_>>()
                    .join("\n");
                let _ = tx.send(ExportEvent::Error(format!("FFmpeg failed:\n{tail}")));
            }
            Err(e) => {
                let _ = tx.send(ExportEvent::Error(format!("Failed waiting for ffmpeg: {e}")));
            }
        }
    });

    ExportHandle { rx, cancelled }
}
