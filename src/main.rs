mod app;
mod media;
mod preview;

use app::VidRemixApp;
use media::probe::check_ffmpeg_available;

fn main() -> eframe::Result<()> {
    let ffmpeg_error = check_ffmpeg_available().err();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([760.0, 640.0])
            .with_min_inner_size([620.0, 540.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        "vid-remix",
        options,
        Box::new(|_cc| Ok(Box::new(VidRemixApp::new(ffmpeg_error)))),
    )
}
