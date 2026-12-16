use super::{HardwareEncoder, MatchMode, QualityPreset, VideoEncoder};
use std::path::Path;

/// Maps an audio playback timestamp `t_audio` to the corresponding source video
/// timestamp under the chosen `MatchMode`.
pub fn map_video_time(t_audio: f64, video_dur: f64, audio_dur: f64, mode: MatchMode) -> f64 {
    if video_dur <= 0.0 || audio_dur <= 0.0 || t_audio <= 0.0 {
        return 0.0;
    }

    match mode {
        MatchMode::Loop => t_audio % video_dur,
        MatchMode::TimeStretch => {
            let scaled = t_audio * (video_dur / audio_dur);
            scaled.clamp(0.0, video_dur)
        }
        MatchMode::PingPong => {
            let cycle = 2.0 * video_dur;
            let m = t_audio % cycle;
            if m <= video_dur {
                m
            } else {
                cycle - m
            }
        }
    }
}

/// Builds the `ffmpeg` CLI arguments for exporting the remixed MP4.
#[allow(clippy::too_many_arguments)]
pub fn build_ffmpeg_args(
    video_path: &Path,
    audio_path: &Path,
    output_path: &Path,
    video_dur: f64,
    audio_dur: f64,
    video_fps: f64,
    mode: MatchMode,
    preset: QualityPreset,
    encoder: VideoEncoder,
) -> Vec<String> {
    let mut args = vec![
        "-y".to_string(),
        "-progress".to_string(),
        "pipe:1".to_string(),
        "-nostats".to_string(),
    ];

    let v_str = video_path.to_string_lossy().into_owned();
    let a_str = audio_path.to_string_lossy().into_owned();
    let out_str = output_path.to_string_lossy().into_owned();
    let dur_str = format!("{audio_dur:.6}");

    match mode {
        MatchMode::Loop => {
            args.extend([
                "-stream_loop".into(),
                "-1".into(),
                "-i".into(),
                v_str,
                "-i".into(),
                a_str,
                "-map".into(),
                "0:v:0".into(),
                "-map".into(),
                "1:a:0".into(),
            ]);
        }
        MatchMode::TimeStretch => {
            let factor = audio_dur / video_dur.max(0.001);
            args.extend([
                "-i".into(),
                v_str,
                "-i".into(),
                a_str,
                "-filter:v".into(),
                format!("setpts={factor:.6}*PTS"),
                "-map".into(),
                "0:v:0".into(),
                "-map".into(),
                "1:a:0".into(),
            ]);
        }
        MatchMode::PingPong => {
            let cycle_frames = ((2.0 * video_dur) * video_fps.max(1.0)).ceil() as u64;
            let filter = format!(
                "[0:v]split[f][r];[r]reverse[rev];[f][rev]concat=n=2:v=1:a=0,loop=loop=-1:size={cycle_frames}:start=0[vout]"
            );
            args.extend([
                "-i".into(),
                v_str,
                "-i".into(),
                a_str,
                "-filter_complex".into(),
                filter,
                "-map".into(),
                "[vout]".into(),
                "-map".into(),
                "1:a:0".into(),
            ]);
        }
    }

    args.extend([
        "-t".into(),
        dur_str,
        "-c:v".into(),
        encoder.ffmpeg_name().into(),
    ]);

    match encoder {
        VideoEncoder::Software => {
            args.extend([
                "-preset".into(),
                preset.x264_preset().into(),
                "-crf".into(),
                preset.crf().into(),
            ]);
        }
        VideoEncoder::Hardware(HardwareEncoder::VideoToolbox) => {
            args.extend(["-q:v".into(), preset.videotoolbox_q().into()]);
        }
        VideoEncoder::Hardware(HardwareEncoder::Nvenc) => {
            args.extend(["-cq".into(), preset.hw_qp().into()]);
        }
        VideoEncoder::Hardware(HardwareEncoder::Qsv) => {
            args.extend(["-global_quality".into(), preset.hw_qp().into()]);
        }
        VideoEncoder::Hardware(HardwareEncoder::Vaapi) => {
            args.extend(["-qp".into(), preset.hw_qp().into()]);
        }
    }

    args.extend([
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-c:a".into(),
        "aac".into(),
        "-b:a".into(),
        "128k".into(),
        "-movflags".into(),
        "+faststart".into(),
        out_str,
    ]);

    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_wraps_at_video_duration() {
        assert!((map_video_time(0.0, 4.0, 10.0, MatchMode::Loop) - 0.0).abs() < 1e-6);
        assert!((map_video_time(5.5, 4.0, 10.0, MatchMode::Loop) - 1.5).abs() < 1e-6);
    }

    #[test]
    fn time_stretch_scales_linearly() {
        assert!((map_video_time(5.0, 4.0, 10.0, MatchMode::TimeStretch) - 2.0).abs() < 1e-6);
        assert!((map_video_time(10.0, 4.0, 10.0, MatchMode::TimeStretch) - 4.0).abs() < 1e-6);
    }

    #[test]
    fn ping_pong_alternates_forward_and_reverse() {
        assert!((map_video_time(2.0, 4.0, 12.0, MatchMode::PingPong) - 2.0).abs() < 1e-6);
        assert!((map_video_time(5.0, 4.0, 12.0, MatchMode::PingPong) - 3.0).abs() < 1e-6);
        assert!((map_video_time(9.0, 4.0, 12.0, MatchMode::PingPong) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn build_args_includes_expected_flags() {
        let args = build_ffmpeg_args(
            Path::new("v.mp4"),
            Path::new("a.mp3"),
            Path::new("out.mp4"),
            5.0,
            10.0,
            30.0,
            MatchMode::TimeStretch,
            QualityPreset::Balanced,
            VideoEncoder::Software,
        );
        assert!(args.contains(&"setpts=2.000000*PTS".to_string()));
        assert!(args.contains(&"libx264".to_string()));
        assert!(args.contains(&"medium".to_string()));
        assert!(args.contains(&"24".to_string()));
        assert!(args.contains(&"128k".to_string()));
    }

    #[test]
    fn build_args_supports_hardware_encoder() {
        let args = build_ffmpeg_args(
            Path::new("v.mp4"),
            Path::new("a.mp3"),
            Path::new("out.mp4"),
            5.0,
            10.0,
            30.0,
            MatchMode::Loop,
            QualityPreset::Balanced,
            VideoEncoder::Hardware(HardwareEncoder::VideoToolbox),
        );
        assert!(args.contains(&"h264_videotoolbox".to_string()));
        assert!(args.contains(&"-q:v".to_string()));
        assert!(args.contains(&"65".to_string()));
        assert!(!args.contains(&"libx264".to_string()));
    }
}
