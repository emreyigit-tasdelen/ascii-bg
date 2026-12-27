# ascii-bg

Procedural ASCII live wallpaper for Windows. It runs behind the desktop icons and draws dense, colored scenes made of real font glyphs, in real time, on the GPU, across any number of monitors.

![Black hole scene drawn with ASCII characters](docs/images/blackhole.png)

## Scenes

| Aquarium | Stars | Flying lanterns |
|---|---|---|
| ![Koi and goldfish over sand](docs/images/aquarium.png) | ![Star field with a shooting star](docs/images/stars.png) | ![Glowing lanterns rising in a night sky](docs/images/lanterns.png) |

The images are captures of the app's own window (HUD off, OLED level 3).

- **Aquarium**: koi and goldfish, bubbles, and algae that the fish eat. Fish species and density are adjustable.
- **Black hole**: light bending is ray traced per character cell. The hole sits on the main monitor and its effects reach the others. Several color palettes.
- **Stars**: drifting stars, faint nebulae and shooting stars.
- **Flying lanterns**: lanterns rise and sway in front of slowly drifting stars.

Nothing is pre-rendered: every entity gets a random genome at spawn, so no two scenes look alike.

## Features

- Any number of monitors, with different sizes and scaling. Adapts when a monitor is plugged in or removed.
- Recovers after an Explorer restart or a GPU reset.
- Pauses when the session is locked, the display is off, or a fullscreen app covers the monitor.
- Four OLED levels, from off to true black.
- A single exe: no installer, no extra runtime files.

## Usage

1. Build the exe (see below) and run it.
2. Control it from the tray icon: scene, colors, fish, OLED level, HUD, start with Windows, quit. The menu is in Turkish.

On the very first run it turns on "start with Windows"; you can turn that off in the tray menu.

- Config: `%APPDATA%\ascii-bg\config.toml`.
- Flags: `--scene aquarium|blackhole|stars|lanterns`, `--seed N`, `--autostart on|off`, `--bench N`, `--fake-monitors "<WxH+X+Y>,..."`.

The [v1.0 release](https://github.com/emreyigit-tasdelen/ascii-bg/releases/tag/v1.0) is older than the current source: it lacks the latest fixes and may need the Microsoft Visual C++ runtime.

## Build

Requirements: Windows 10/11, Rust (stable), a GPU with DX12 or Vulkan.

```
cargo build --release
```

`scripts/release.ps1 -Version X` builds the release exe and writes `dist/ascii-bg-X-win64.zip` plus a `.sha256` file.

## Docs

`docs/ARCHITECTURE.md`, `docs/STYLE.md`, `docs/DECISIONS.md`, `docs/PERF.md`, `docs/scenes/`, `docs/ROADMAP.md`.

## Contributing: pre-commit check

Install the hook (PowerShell, from the repo root):

```
Set-Content .git/hooks/pre-commit "#!/bin/sh`npowershell -NoProfile -ExecutionPolicy Bypass -File scripts/precommit-check.ps1"
```

It blocks commits containing personal paths, token-like strings or large binaries.

## Notes

Unsigned executables may trigger antivirus or application-control warnings, especially when embedding into desktop windows or writing the autostart registry key. This is expected; allow the exe if you trust your build.

## License

Source-available, free to use/modify/distribute, but **not for AI training** (see `LICENSE`). This is not an OSI open-source license. Embedded font: see `assets/font/` (OFL). Inspired by the ASCII art community.

Wallpaper signature (bottom-right of the desktop): `github.com/emreyigit-tasdelen`.
