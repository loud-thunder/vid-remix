# vid-remix

[![Rust](https://img.shields.io/badge/built_with-Rust-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![FFmpeg](https://img.shields.io/badge/powered_by-FFmpeg-007808?logo=ffmpeg&logoColor=white)](https://ffmpeg.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Match any video's duration to an audio track—with live preview and one-click MP4 export.**

`vid-remix` is a fast, lightweight desktop app for creators, editors, and musicians who need to sync a video clip to a song, voiceover, or sound effect without opening a heavy timeline editor. Drop in your video and audio, pick how you want the timing matched, preview the result in real time, and export a ready-to-share MP4.

---

## Why vid-remix?

- **No bloated NLE required** — Skip multi-track timelines when all you need is a clean audio-video duration match.
- **Instant visual feedback** — Scrub and play back your remixed video synced to your audio before committing to an export.
- **Predictable, high-quality output** — Exports standard H.264 + AAC `.mp4` files ready for social media, YouTube, or client delivery.

---

## Features

- **Three Duration-Matching Modes**
  - **Loop / Repeat** — Repeats the video from the start and cuts cleanly at the end of the audio.
  - **Time-Stretch** — Scales video playback speed up or down to match the exact audio duration.
  - **Ping-Pong** — Alternates forward and reverse playback for seamless, jump-free loops.
- **Live Synchronized Preview** — Play, pause, and scrub through the matched video and audio in real time.
- **Drag-and-Drop Workflow** — Drop video and audio files directly into the window, or use the built-in file browser.
- **Flexible Export Presets** — Choose between **Fast**, **Balanced**, and **High** quality H.264 + AAC MP4 presets, with background encoding and cancel support.

---

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (2021 edition or newer)
- [FFmpeg](https://ffmpeg.org/download.html) (`ffmpeg` and `ffprobe` available on your `PATH`)

---

## Quick Start

```bash
# Clone the repository
git clone https://github.com/loud-thunder/vid-remix.git
cd vid-remix

# Run the application
cargo run --release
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
