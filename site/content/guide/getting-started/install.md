+++
title = "Install"
description = "Download a release for your system, or build from source."
weight = 1
aliases = ["guide/install/"]
+++

Releases are published on the
[GitHub releases page](https://github.com/NeoTech/Camcraft/releases). Each
release carries builds for Windows x64, Linux x86_64, macOS (Apple Silicon)
and Arch Linux.

## Windows

- **Portable zip:** unzip it anywhere and run `camcraft-ui.exe`.
- **Installer** (`camcraft-<version>-win-x64-setup.exe`): installs for the
  current user, without an administrator prompt.

If the app closes at startup, the display freezes, or you need to report a
problem, see [Windows troubleshooting](@/guide/reference/windows-troubleshooting.md).

## Linux

- **DEB or RPM:** install the package and start **CamCraft** from the
  application menu, or run `camcraft`.
- **TAR.GZ:** extract it and run `./camcraft-ui` from the extracted folder.
- **AppImage:** `chmod +x` the file and run it; nothing is installed.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, then run
  `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, then
  `flatpak run io.github.NeoTech.Camcraft`. The Freedesktop runtime is
  downloaded separately the first time.
- **Arch Linux:** install the `pkg.tar.zst` from the release, or build the
  recipe in the repository's `aur/` folder with `makepkg -si`.

## macOS

Open the DMG and drag `CamCraft.app` to Applications, or extract the ZIP.
Releases built with Developer ID credentials are signed and notarized.
Other builds use ad hoc signing. If macOS 15 or later blocks an ad hoc
release, first try to open the app. If you trust the download, go to
**System Settings → Privacy & Security** and choose **Open Anyway**.
See [Apple's first-launch instructions](https://support.apple.com/en-us/102445).

The app runs from `CamCraft.app/Contents/MacOS/camcraft-ui`. The
command-line tool (`camcraft-cli`) and the post processor (`post`) sit in
the same `MacOS` folder. The release files are for Apple Silicon Macs:
`camcraft-<version>-macos-arm64.dmg` (the disk image) and
`camcraft-<version>-macos-arm64.zip` (the portable archive, which holds
`CamCraft.app`).

## What is in the archives

The portable archives carry the desktop app (`camcraft-ui`), the
command-line tool (`camcraft-cli`), the standalone post processor (`post`),
and the assets the app needs: post processors, machine definitions, icons,
fonts and themes.

## Build from source

You need Rust 1.95 or newer.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

The command line is described, with runnable examples, in
[Command line](@/guide/automate/cli.md).
