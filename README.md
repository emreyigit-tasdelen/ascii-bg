# ascii-bg

Procedural ASCII live wallpaper for Windows. It runs behind the desktop icons and draws dense, colored scenes made of real font glyphs, in real time, on the GPU, across any number of monitors.

Scenes: aquarium (koi and goldfish), black hole, stars, flying lanterns. Nothing is pre-rendered: every entity gets a random genome at spawn, so no two scenes look alike.

Status: early development (see `docs/ROADMAP.md`).

## Build

Requirements: Windows 10/11, Rust (stable), a GPU with DX12 or Vulkan.

```
cargo build --release
```

## Usage

- Run the exe; control it from the tray icon (scene, HUD, autostart, quit).
- Config: `%APPDATA%\ascii-bg\config.toml`.
- Flags: `--seed N`, `--bench N`, `--fake-monitors "<WxH+X+Y>,..."`.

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

Wallpaper signature (bottom-right of the desktop): `github.com/emreyigit-tasdelen` (can be turned off with `signature = false`).

## Release
`scripts/release.ps1 -Version X` builds the release exe and writes `dist/ascii-bg-X-win64.zip` plus a `.sha256` file.
Scenes: black hole, aquarium, stars, lanterns (`--scene NAME`). Screenshots are not included yet.
