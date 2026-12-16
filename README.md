# vid-remix ✂️

[![Rust](https://img.shields.io/badge/built_with-Rust-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![egui](https://img.shields.io/badge/UI-egui%20%2F%20eframe-4B8BBE)](https://github.com/emilk/egui)
[![FFmpeg](https://img.shields.io/badge/powered_by-FFmpeg-007808?logo=ffmpeg&logoColor=white)](https://ffmpeg.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

`vid-remix` is a native, lightweight desktop application built in Rust for creators, editors, and musicians who need to sync a video clip to a song, voiceover, or sound effect without spinning up a heavy timeline editor. Drop in your video and audio, pick a timing strategy, preview the result in real time, and export a ready-to-share MP4.

![vid-remix](docs/screenshot.png)

---

## Why vid-remix?

- **Zero-bloat workflow** — Skip multi-track NLEs when all you need is a clean audio-video duration match.
- **Real-time visual feedback** — Scrub and play back your remixed video locked to your audio before committing to an encode.
- **Production-ready output** — Exports standard H.264 + AAC `.mp4` files ready for social media, YouTube, or client delivery.
- **Native performance** — Compiled to a single fast binary with an immediate-mode GPU-accelerated UI (`egui`) and non-blocking background encoding.

---

## Duration-Matching Modes

| Mode | Behavior | Best For |
| :--- | :--- | :--- |
| **Loop / Repeat** | Repeats the video from the start and cuts cleanly at the end of the audio. | Music visualizers, B-roll loops, ambient backgrounds |
| **Time-Stretch** | Scales video playback speed up or down to match the exact audio duration. | Timelapses, syncing action clips to voiceovers |
| **Ping-Pong** | Alternates forward and reverse playback for seamless, jump-free loops. | Short motion clips, GIF-style loops, abstract visuals |

---

## Key Features

- **Live Synchronized Preview** — Play, pause, and scrub through the matched video and audio in real time.
- **Drag-and-Drop Media Loading** — Drop video and audio files directly into the window, or use the native file dialog.
- **Flexible Export Presets** — Choose between **Fast**, **Balanced**, and **High** quality H.264 + AAC MP4 presets.
- **Hardware-Accelerated Encoding** — Auto-detects hardware H.264 encoders (VideoToolbox, NVENC, QSV, VAAPI) for much faster renders, with a software (`libx264`) fallback and a manual Hardware/Software toggle.
- **Non-Blocking Background Export** — Encode in the background with live progress and instant cancel support.

---

## Tech Stack & Architecture

- **Language:** Rust (2021 edition)
- **GUI:** [`eframe`](https://crates.io/crates/eframe) / [`egui`](https://crates.io/crates/egui) for a responsive, immediate-mode native interface
- **Audio Playback:** [`rodio`](https://crates.io/crates/rodio) for low-latency audio playback and synchronization
- **Media Processing:** `ffmpeg` & `ffprobe` (parsed via `serde_json`) for stream inspection, frame extraction, and H.264/AAC encoding
- **Native Integration:** [`rfd`](https://crates.io/crates/rfd) for native OS file dialogs and [`tempfile`](https://crates.io/crates/tempfile) for safe temporary workspace management

---

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (2021 edition or newer)
- [FFmpeg](https://ffmpeg.org/download.html) (`ffmpeg` and `ffprobe` available on your `PATH`)

---

## Installation on macOS

### Quick Install (One-Liner)

Download the latest release binary (`v1.1.0`) directly from GitHub Releases into `~/.local/bin/vid-remix`:

```bash
mkdir -p ~/.local/bin && \
curl -fsSL https://github.com/loud-thunder/vid-remix/releases/download/v1.1.0/vid-remix -o ~/.local/bin/vid-remix && \
chmod +x ~/.local/bin/vid-remix
```

### PATH Setup

Make sure `~/.local/bin` is in your `$PATH` (add this to `~/.zshrc` if needed):

```bash
export PATH="$HOME/.local/bin:$PATH"
```

### macOS Gatekeeper Note

If macOS blocks execution of the downloaded binary because it is unnotarized (it may be `SIGKILL`ed with "terminated by signal" on first run), run the following fix sequence:

```bash
# macOS 15+ (Sequoia and newer): the blocking attribute is com.apple.provenance
xattr -d com.apple.provenance ~/.local/bin/vid-remix

# If it is still killed, ad-hoc re-sign the binary — this is often the step that actually fixes it:
codesign -s - --force ~/.local/bin/vid-remix

# Pre-Sequoia macOS: clear the quarantine attribute instead
xattr -d com.apple.quarantine ~/.local/bin/vid-remix
```

> Tip: diagnose first with `xattr -l ~/.local/bin/vid-remix`. If `com.apple.quarantine` is absent (common on macOS 15+), go straight to the `com.apple.provenance` removal and re-sign steps above.

### Building from Source

Alternatively, clone the repository and build with Cargo:

```bash
git clone https://github.com/loud-thunder/vid-remix.git
cd vid-remix
cargo build --release
```

Or install straight from crates.io:

```bash
cargo install vid-remix
```

---

## How to Use

1. **Load your media** — Drag and drop a video file and an audio file into `vid-remix` (or click **Browse...**).
2. **Choose a match mode** — Select **Loop / Repeat**, **Time-Stretch**, or **Ping-Pong**.
3. **Preview** — Hit play or scrub the timeline to verify the sync.
4. **Export** — Pick a quality preset (**Fast**, **Balanced**, or **High**) and export your `.mp4`.

---

## License

This project is licensed under the [MIT License](LICENSE).
