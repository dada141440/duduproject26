# TikTok LIVE Studio Lite

![TikTok LIVE Studio Lite](assets/banner.jpg)

**[Download the Windows installer](https://github.com/hayzeedsukacuking/tiktok-studio-lite/releases/latest)** · [Panduan Bahasa Indonesia](docs/PANDUAN-ID.md) · [User guide](docs/USER_GUIDE.md) · [Changelog](CHANGELOG.md)

Studio Lite is an unofficial Windows 10 and 11 x64 app for streaming to TikTok and recording locally. Build a scene from a game, a camera and a browser overlay, mix your audio, then check the Program monitor before going live. TikTok determines whether your account can stream.

> **Which version should I use?** The latest published installer is [v1.6.4](https://github.com/hayzeedsukacuking/tiktok-studio-lite/releases/tag/v1.6.4). The `main` branch includes [unreleased changes](CHANGELOG.md#unreleased). To build the published version, check out its tag.

## Set up your first stream

1. Download `TikTok-LIVE-Studio-Lite-Setup.exe` and `SHA256SUMS.txt` from the same release. Compare the installer hash with the entry in the checksum file.
2. Close Studio Lite, run Setup and let Engine Setup finish. Lite uses the compatible TikTok LIVE Studio 1.41.2 runtime. The repository contains no TikTok runtime binaries.
3. Sign in, choose **Landscape** or **Portrait** in **Scenes**, then click **+** under **Sources**. Choose **Game Capture** for a game or **Window Capture** for a single app.
4. Check Desktop Audio and Mic/Aux in **Audio Mixer**. Make a short recording to check sound, cropping and overlay placement.
5. Open **Manage Broadcast**, set your title and category, then select **Start Streaming**.

## Inside the studio

| Task | Where to start |
| --- | --- |
| Arrange scenes | Keep separate scene collections for landscape and portrait. Both use the same mixer. [Back up scenes](docs/USER_GUIDE.md#scene-backup-and-restore) before moving to another PC. |
| Edit during a stream | In Studio Mode, prepare changes in Preview. Use **Transition** to send them to Program. |
| Add overlays | Combine Browser Source, Alert Box, images, text and solid colors. Crop a layer with **Alt + drag**. |
| Read chat while gaming | Pop out **Live Feed** and adjust its zoom, background and event filters. |
| Connect a phone | Use the existing [Mobile Casting](docs/USER_GUIDE.md#mobile-casting-optional) support for Android or iPhone. |
| Send video to another app | Use [OBS Virtual Camera](docs/USER_GUIDE.md#virtual-camera) with a compatible Windows driver. Audio stays separate. |
| Review a stream | Open the post-stream summary to review activity and chat. |

![Studio Lite workspace with the scene editor, mixer and Live Feed in v1.6.3](assets/screenshots/workspace-live-feed.png)

## Development build

The public source adds account switching, a configurable highlight shortcut, Live Feed and Alert Box presets, and session log history. See [the development guide](docs/USER_GUIDE.md#development-build) for availability and controls.

For preview stutter, start with [troubleshooting](docs/TROUBLESHOOTING.md). The [performance notes](docs/PERFORMANCE.md) include the test setup and distinguish startup memory from memory used during a stream.

## Build from source

Use Windows x64, Rust 1.88 with the MSVC build tools and Windows SDK, and Node.js 20 or newer with npm. From the repository root run

```powershell
.\scripts\build_setup.ps1
```

The installer is written to `target\release\TikTok-LIVE-Studio-Lite-Setup.exe`. See [Contributing](CONTRIBUTING.md) for tests and [Security](SECURITY.md) for private vulnerability reports.

## License


**[GPL-3.0-only](./LICENSE)** with preservation of legal notices and author attribution under GPL-3.0 Section 7(b) in **[NOTICE](./NOTICE)**. Copies and derivative works must keep `LICENSE` and `NOTICE` intact (and preserve the credit to `hayzeedsukacuking` and repository URL in any About/Legal screen they display), and comply with GPL-3.0 Sections 4–6. *(A link back to this repository in your project's README is appreciated as a courtesy, though not a license condition.)*

For an inventory of modules that reimplement TikTok LIVE Studio 1.41.2 protocols and behaviors for local interoperability, see **[docs/PROVENANCE.md](./docs/PROVENANCE.md)**.
