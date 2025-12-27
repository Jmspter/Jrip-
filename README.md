# Jrip

**Jrip** is a small desktop application written in Rust using the **iced** GUI library. It lets you browse directories and extract audio from video files (by default, `.mkv`) using `ffmpeg`.

## Features

- Lightweight GUI with a macOS-inspired look
- Directory browsing
- One-click audio extraction (creates `output.mp3` in the file's directory)
- Status messages for success/failure

## Requirements

- Rust (rustc + cargo)
- ffmpeg (available in PATH). On Debian/Ubuntu: `sudo apt install ffmpeg`

## Building

From the project root, run:

```bash
cargo build --release
```

Or to run in development mode:

```bash
cargo run
```

## Usage

1. Start the app (`cargo run` or the executable at `target/release/jrip`).
2. Navigate folders by clicking on directories.
3. For supported video files (.mkv by default), click **Jrip** to extract audio. The file `output.mp3` will be created in the same folder as the video.

Note: to support other file types, update the `get_files` function to filter additional extensions.

## Visual customization

Styles are defined in `src/main.rs`:

- `macos_button_style` — secondary buttons
- `macos_primary_button_style` — primary (blue) button
- `dir_button_style` — directory/file items

Change colors, shadows, and radii to adjust the look.

## Suggested manual tests

- Verify navigation and clicking **Jrip** for `.mkv` files.
- Test behavior when `ffmpeg` is not available to confirm the failure message appears.
