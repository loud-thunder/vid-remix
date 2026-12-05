use egui::ColorImage;
use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

pub const PREVIEW_FPS: f64 = 24.0;
const MAX_CACHED_FRAMES: usize = 300;
const CHUNK_FRAMES: usize = 72;

struct DecodedChunk {
    generation: u64,
    start_frame: usize,
    frames: Vec<ColorImage>,
}

pub struct VideoFrameCache {
    video_path: Option<PathBuf>,
    preview_w: usize,
    preview_h: usize,
    generation: u64,
    cache: HashMap<usize, ColorImage>,
    lru: VecDeque<usize>,
    in_flight_start: Option<usize>,
    rx: mpsc::Receiver<DecodedChunk>,
    tx: mpsc::Sender<DecodedChunk>,
}

impl Default for VideoFrameCache {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            video_path: None,
            preview_w: 640,
            preview_h: 360,
            generation: 0,
            cache: HashMap::new(),
            lru: VecDeque::new(),
            in_flight_start: None,
            rx,
            tx,
        }
    }
}

impl VideoFrameCache {
    pub fn load(&mut self, path: &Path, src_w: u32, src_h: u32) {
        self.generation += 1;
        self.video_path = Some(path.to_path_buf());
        self.cache.clear();
        self.lru.clear();
        self.in_flight_start = None;

        let (w, h) = fit_preview_size(src_w, src_h, 640, 360);
        self.preview_w = w;
        self.preview_h = h;

        // Pre-warm the first chunk immediately.
        self.request_chunk(0);
    }

    pub fn poll(&mut self) -> bool {
        let mut updated = false;
        while let Ok(chunk) = self.rx.try_recv() {
            if chunk.generation != self.generation {
                continue;
            }
            self.in_flight_start = None;
            for (offset, img) in chunk.frames.into_iter().enumerate() {
                let idx = chunk.start_frame + offset;
                if !self.cache.contains_key(&idx) {
                    if self.lru.len() >= MAX_CACHED_FRAMES {
                        if let Some(evict) = self.lru.pop_front() {
                            self.cache.remove(&evict);
                        }
                    }
                    self.lru.push_back(idx);
                    self.cache.insert(idx, img);
                }
            }
            updated = true;
        }
        updated
    }

    pub fn get_frame(&mut self, t_video: f64) -> Option<&ColorImage> {
        let frame_idx = (t_video.max(0.0) * PREVIEW_FPS).round() as usize;
        if !self.cache.contains_key(&frame_idx) {
            let chunk_start = (frame_idx / CHUNK_FRAMES) * CHUNK_FRAMES;
            if self.in_flight_start != Some(chunk_start) {
                self.request_chunk(chunk_start);
            }
        }
        self.cache.get(&frame_idx)
    }

    fn request_chunk(&mut self, start_frame: usize) {
        let Some(path) = self.video_path.clone() else {
            return;
        };
        self.in_flight_start = Some(start_frame);
        let gen = self.generation;
        let w = self.preview_w;
        let h = self.preview_h;
        let tx = self.tx.clone();
        let seek_secs = start_frame as f64 / PREVIEW_FPS;

        thread::spawn(move || {
            let mut cmd = Command::new("ffmpeg");
            if seek_secs > 0.0 {
                cmd.args(["-ss", &format!("{seek_secs:.3}")]);
            }
            cmd.args(["-v", "error", "-i"])
                .arg(&path)
                .args([
                    "-vf",
                    &format!("scale={w}:{h},fps={PREVIEW_FPS}"),
                    "-frames:v",
                    &CHUNK_FRAMES.to_string(),
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgb24",
                    "-",
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::null());

            let Ok(mut child) = cmd.spawn() else {
                return;
            };
            let Some(mut stdout) = child.stdout.take() else {
                return;
            };

            let frame_bytes = w * h * 3;
            let mut buf = vec![0u8; frame_bytes];
            let mut frames = Vec::new();

            while stdout.read_exact(&mut buf).is_ok() {
                frames.push(ColorImage::from_rgb([w, h], &buf));
            }
            let _ = child.wait();

            if !frames.is_empty() {
                let _ = tx.send(DecodedChunk {
                    generation: gen,
                    start_frame,
                    frames,
                });
            }
        });
    }
}

fn fit_preview_size(src_w: u32, src_h: u32, max_w: u32, max_h: u32) -> (usize, usize) {
    if src_w == 0 || src_h == 0 {
        return (640, 360);
    }
    let scale = (max_w as f64 / src_w as f64)
        .min(max_h as f64 / src_h as f64)
        .min(1.0);
    let mut w = ((src_w as f64 * scale).round() as usize).max(2);
    let mut h = ((src_h as f64 * scale).round() as usize).max(2);
    if !w.is_multiple_of(2) {
        w -= 1;
    }
    if !h.is_multiple_of(2) {
        h -= 1;
    }
    (w, h)
}
