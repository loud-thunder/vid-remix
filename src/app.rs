use crate::media::export::{start_export, ExportEvent, ExportHandle};
use crate::media::probe::{probe_audio, probe_video};
use crate::media::{
    detect_hardware_encoder, AudioInfo, HardwareEncoder, MatchMode, QualityPreset, VideoEncoder,
    VideoInfo,
};
use crate::preview::audio::AudioPlayer;
use crate::preview::video::VideoFrameCache;
use crate::preview::PreviewClock;
use eframe::egui;
use std::path::PathBuf;

pub struct VidRemixApp {
    ffmpeg_error: Option<String>,
    video: Option<VideoInfo>,
    audio: Option<AudioInfo>,
    mode: MatchMode,
    preset: QualityPreset,
    hardware_encoder: Option<HardwareEncoder>,
    use_hardware_encoder: bool,

    clock: PreviewClock,
    audio_player: AudioPlayer,
    video_cache: VideoFrameCache,
    preview_tex: Option<egui::TextureHandle>,

    export_handle: Option<ExportHandle>,
    export_progress: f32,
    status_msg: Option<(bool, String)>,
}

impl VidRemixApp {
    pub fn new(ffmpeg_error: Option<String>) -> Self {
        let hardware_encoder = if ffmpeg_error.is_none() {
            detect_hardware_encoder()
        } else {
            None
        };
        let use_hardware_encoder = hardware_encoder.is_some();
        Self {
            ffmpeg_error,
            video: None,
            audio: None,
            mode: MatchMode::Loop,
            preset: QualityPreset::Balanced,
            hardware_encoder,
            use_hardware_encoder,
            clock: PreviewClock::default(),
            audio_player: AudioPlayer::default(),
            video_cache: VideoFrameCache::default(),
            preview_tex: None,
            export_handle: None,
            export_progress: 0.0,
            status_msg: None,
        }
    }

    fn load_video(&mut self, path: PathBuf) {
        match probe_video(&path) {
            Ok(info) => {
                self.video_cache.load(&info.path, info.width, info.height);
                self.preview_tex = None;
                self.video = Some(info);
                self.status_msg = None;
            }
            Err(e) => {
                self.status_msg = Some((true, format!("Video error: {e}")));
            }
        }
    }

    fn load_audio(&mut self, path: PathBuf) {
        match probe_audio(&path) {
            Ok(info) => {
                self.clock.pause();
                self.audio_player.load(&info.path);
                self.clock.set_duration(info.duration);
                self.clock.seek(0.0);
                self.audio = Some(info);
                self.status_msg = None;
            }
            Err(e) => {
                self.status_msg = Some((true, format!("Audio error: {e}")));
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if matches!(
                    ext.as_str(),
                    "mp3" | "wav" | "flac" | "m4a" | "aac" | "ogg" | "opus" | "wma"
                ) {
                    self.load_audio(path);
                } else {
                    self.load_video(path);
                }
            }
        }
    }

    fn poll_background(&mut self, ctx: &egui::Context) {
        if let Some(Err(e)) = self.audio_player.poll() {
            self.status_msg = Some((true, e));
        }

        if self.video_cache.poll() {
            ctx.request_repaint();
        }

        if let Some(handle) = &self.export_handle {
            let mut finished = false;
            while let Ok(ev) = handle.rx.try_recv() {
                match ev {
                    ExportEvent::Progress(p) => self.export_progress = p,
                    ExportEvent::Done(path) => {
                        self.status_msg =
                            Some((false, format!("Exported to {}", path.display())));
                        finished = true;
                    }
                    ExportEvent::Error(e) => {
                        self.status_msg = Some((true, e));
                        finished = true;
                    }
                    ExportEvent::Cancelled => {
                        self.status_msg = Some((false, "Export cancelled.".into()));
                        finished = true;
                    }
                }
            }
            if finished {
                self.export_handle = None;
            } else {
                ctx.request_repaint();
            }
        }
    }

    fn update_playback(&mut self, ctx: &egui::Context) {
        if self.clock.playing {
            let ended = self.clock.advance();
            if ended {
                self.audio_player.stop();
            } else {
                ctx.request_repaint();
            }
        }

        if let Some(video) = &self.video {
            let t_vid = if self.audio.is_some() {
                self.clock.current_video_time(video.duration, self.mode)
            } else {
                0.0
            };
            if let Some(img) = self.video_cache.get_frame(t_vid) {
                match &mut self.preview_tex {
                    Some(tex) => tex.set(img.clone(), egui::TextureOptions::LINEAR),
                    None => {
                        self.preview_tex = Some(ctx.load_texture(
                            "preview_frame",
                            img.clone(),
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                }
            }
        }
    }

    fn start_export_dialog(&mut self) {
        let (Some(video), Some(audio)) = (&self.video, &self.audio) else {
            return;
        };
        let default_name = format!(
            "{}_remixed.mp4",
            video
                .path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output")
        );
        if let Some(out_path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("MP4 Video", &["mp4"])
            .save_file()
        {
            self.clock.pause();
            self.audio_player.pause();
            self.export_progress = 0.0;
            self.status_msg = None;
            let encoder = if self.use_hardware_encoder {
                self.hardware_encoder
                    .map(VideoEncoder::Hardware)
                    .unwrap_or(VideoEncoder::Software)
            } else {
                VideoEncoder::Software
            };
            self.export_handle = Some(start_export(
                video.path.clone(),
                audio.path.clone(),
                out_path,
                video.duration,
                audio.duration,
                video.fps,
                self.mode,
                self.preset,
                encoder,
            ));
        }
    }
}

impl eframe::App for VidRemixApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dropped_files(ctx);
        self.poll_background(ctx);
        self.update_playback(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("vid-remix");
            ui.label("Match a video's duration to an audio file and export as MP4.");
            ui.add_space(6.0);

            if let Some(err) = &self.ffmpeg_error {
                ui.colored_label(egui::Color32::RED, err);
                return;
            }

            // Input file cards
            ui.columns(2, |cols| {
                cols[0].group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong("Audio File");
                        if ui.button("Browse...").clicked() {
                            if let Some(p) = rfd::FileDialog::new()
                                .add_filter(
                                    "Audio",
                                    &["mp3", "wav", "flac", "m4a", "aac", "ogg", "opus"],
                                )
                                .pick_file()
                            {
                                self.load_audio(p);
                            }
                        }
                    });
                    if let Some(a) = &self.audio {
                        let name = a.path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                        ui.label(name);
                        ui.small(format!(
                            "{} | {} Hz | {}",
                            format_time(a.duration),
                            a.sample_rate,
                            a.codec
                        ));
                    } else {
                        ui.weak("Drop an audio file here or click Browse...");
                    }
                });

                cols[1].group(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong("Video File");
                        if ui.button("Browse...").clicked() {
                            if let Some(p) = rfd::FileDialog::new()
                                .add_filter("Video", &["mp4", "mov", "mkv", "webm", "avi"])
                                .pick_file()
                            {
                                self.load_video(p);
                            }
                        }
                    });
                    if let Some(v) = &self.video {
                        let name = v.path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                        ui.label(name);
                        ui.small(format!(
                            "{} | {}x{} @ {:.1} fps | {}",
                            format_time(v.duration),
                            v.width,
                            v.height,
                            v.fps,
                            v.codec
                        ));
                    } else {
                        ui.weak("Drop a video file here or click Browse...");
                    }
                });
            });

            ui.add_space(8.0);

            // Preview area
            ui.group(|ui| {
                let avail_w = ui.available_width();
                let preview_h = 260.0_f32;
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(avail_w, preview_h), egui::Sense::hover());
                ui.painter().rect_filled(rect, 4.0, egui::Color32::BLACK);

                if let Some(tex) = &self.preview_tex {
                    let tex_size = tex.size_vec2();
                    let scale = (rect.width() / tex_size.x).min(rect.height() / tex_size.y);
                    let draw_size = tex_size * scale;
                    let draw_rect = egui::Rect::from_center_size(rect.center(), draw_size);
                    ui.painter().image(
                        tex.id(),
                        draw_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                } else {
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "Load a video and audio file to preview",
                        egui::FontId::proportional(14.0),
                        egui::Color32::GRAY,
                    );
                }

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let can_play =
                        self.video.is_some() && self.audio.is_some() && self.audio_player.is_ready();
                    ui.add_enabled_ui(can_play, |ui| {
                        let label = if self.clock.playing { "Pause" } else { "Play" };
                        if ui.button(label).clicked() {
                            if self.clock.playing {
                                self.clock.pause();
                                self.audio_player.pause();
                            } else {
                                self.clock.play();
                                self.audio_player.play_from(self.clock.position);
                            }
                        }
                    });

                    let mut pos = self.clock.position;
                    let dur = self.clock.duration.max(0.01);
                    let slider = egui::Slider::new(&mut pos, 0.0..=dur).show_value(false);
                    if ui.add_enabled(can_play, slider).changed() {
                        self.clock.seek(pos);
                        if self.clock.playing {
                            self.audio_player.play_from(pos);
                        }
                    }

                    ui.monospace(format!(
                        "{} / {}",
                        format_time(self.clock.position),
                        format_time(self.clock.duration)
                    ));
                });

                if self.audio_player.is_loading {
                    ui.small("Decoding audio for preview...");
                }
            });

            ui.add_space(8.0);

            // Mode & Export Controls
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.strong("Matching Mode:");
                    for m in [MatchMode::Loop, MatchMode::TimeStretch, MatchMode::PingPong] {
                        ui.radio_value(&mut self.mode, m, m.label());
                    }
                });
                ui.small(self.mode.description());

                if let (Some(v), Some(a)) = (&self.video, &self.audio) {
                    let ratio = a.duration / v.duration.max(0.001);
                    let summary = match self.mode {
                        MatchMode::Loop => format!("Video will repeat {ratio:.2}x"),
                        MatchMode::TimeStretch => {
                            let speed = v.duration / a.duration.max(0.001);
                            format!("Playback speed: {speed:.2}x")
                        }
                        MatchMode::PingPong => {
                            format!("Ping-pong cycles: {:.2}x", ratio / 2.0)
                        }
                    };
                    ui.small(summary);
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.strong("Quality:");
                    for p in [QualityPreset::Fast, QualityPreset::Balanced, QualityPreset::High] {
                        ui.radio_value(&mut self.preset, p, p.label());
                    }

                    ui.separator();
                    let hw_label = match self.hardware_encoder {
                        Some(hw) => format!("Hardware ({})", hw.ffmpeg_name()),
                        None => "Hardware (unavailable)".to_string(),
                    };
                    ui.add_enabled(
                        self.hardware_encoder.is_some(),
                        egui::Checkbox::new(&mut self.use_hardware_encoder, hw_label),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(handle) = &self.export_handle {
                            if ui.button("Cancel").clicked() {
                                handle.cancel();
                            }
                            ui.add(
                                egui::ProgressBar::new(self.export_progress)
                                    .desired_width(180.0)
                                    .show_percentage(),
                            );
                        } else {
                            let ready = self.video.is_some() && self.audio.is_some();
                            if ui
                                .add_enabled(ready, egui::Button::new("Export MP4..."))
                                .clicked()
                            {
                                self.start_export_dialog();
                            }
                        }
                    });
                });
            });

            if let Some((is_err, msg)) = &self.status_msg {
                ui.add_space(6.0);
                let color = if *is_err {
                    egui::Color32::RED
                } else {
                    egui::Color32::from_rgb(80, 200, 120)
                };
                ui.colored_label(color, msg);
            }
        });
    }
}

fn format_time(secs: f64) -> String {
    let total = secs.max(0.0);
    let mins = (total / 60.0).floor() as u64;
    let rem = total - (mins as f64 * 60.0);
    format!("{mins:02}:{rem:04.1}")
}
