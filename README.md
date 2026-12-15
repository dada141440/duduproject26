# TikTok LIVE Studio Lite

![TikTok LIVE Studio Lite](./assets/banner.jpg)

> [!CAUTION]
> Unofficial project provided "as is". Use entirely at your own risk; `hayzeedsukacuking` and contributors are not liable for account restrictions, stream issues, or data loss.

Lightweight Rust desktop client with an OBS layout powered by TikTok's official streaming engine.

**v1.6.2 · Windows 10/11 x64** · [Download](https://github.com/hayzeedsukacuking/tiktok-studio-lite/releases/latest) · [Changelog](CHANGELOG.md) · [User guide](docs/USER_GUIDE.md)

## Installation

1. Download **`TikTok-LIVE-Studio-Lite-Setup.exe`** (and verify against **`SHA256SUMS.txt`**) from the [latest release](https://github.com/hayzeedsukacuking/tiktok-studio-lite/releases/latest).
2. Run the installer, choose the install folder and shortcuts, and click **Install Now**.
3. Open **TikTok LIVE Studio Lite** from Start Menu or Desktop, sign in, and go LIVE.

To uninstall, close Studio Lite and select **TikTok LIVE Studio Lite** in Windows **Installed apps**. For a clean removal, check **Also remove Studio Lite login, profiles and cache**, then click **Uninstall** and **Finish**. The uninstaller removes itself after closing and deletes the installation folder only if empty.

## Landscape and portrait scenes

Choose **Landscape** or **Portrait** above the scene list. Narrow docks show **16:9** and **9:16** instead. The first switch copies the current scenes and fits them to the other orientation. Later edits, scene selection and resolution are saved separately for each mode. Audio mixer settings are shared.

Switching clears undo and redo history. Finish streaming, recording or pending operations before switching. **Settings → Video → Lock orientation outside the Scenes tabs** keeps other controls from changing orientation accidentally.

## Studio workflow

- **Sources** supports game, window and display capture, cameras, local media and browser overlays. Import scenes from OBS Studio or Streamlabs Desktop.
- **Studio Mode** separates Preview and Program. Transition a scene to Program to change what viewers see.
- **Live Feed** shows chat and events. Customize the dock and pop-out under **Live Feed > Settings > Custom CSS**. Alert Box styling is independent.
- **Tools > Extension Hub** provides optional Mobile Casting and the Viewer Wishes gift catalog.
- **Help > LIVE Diagnostics** shows recent capture, encoder and outgoing video statistics. Auto-sync can retry a reconnect up to three times. Selecting Stop cancels pending retries.

See [source controls and troubleshooting](docs/USER_GUIDE.md#source-controls) and [performance measurement](docs/PERFORMANCE.md).

## Supported TikTok LIVE Studio Runtime

Studio Lite uses **TikTok LIVE Studio `1.41.2`** (Windows x64). If the official app updates to an unsupported version such as `1.42.0`, Lite keeps its compatible engine. If the engine is missing, incompatible or lacks the browser capture schema, let Engine Setup finish downloading a compatible engine from TikTok. You do not need to downgrade the official app or delete your profile.

## Screenshots

*Earlier Windows screenshots (v1.5.2). The Scenes tabs were added in v1.6.2.*

### Main Studio Workspace & Live Feed

![TikTok LIVE Studio Lite Workspace & Live Feed](./assets/screenshots/workspace-live-feed.png)

### Key Menus

Select a menu name to view its full-size screenshot.

| [Manage Broadcast](./assets/screenshots/manage-broadcast.png) | [Settings & Hotkeys](./assets/screenshots/settings-hotkeys.png) | [Live Feed Settings](./assets/screenshots/live-feed-settings.png) |
| :---: | :---: | :---: |
| ![Manage Broadcast](./assets/screenshots/manage-broadcast.png) | ![Settings & Hotkeys](./assets/screenshots/settings-hotkeys.png) | ![Live Feed Settings](./assets/screenshots/live-feed-settings.png) |
| Stream title, Gaming Category & Game Tag picker, Boost Cards | Stream, Output, Audio, Video, Adaptive, Hotkeys & About | Event filters, Dark/Light appearance and custom CSS |

## Build from Source

Requires Rust `1.88+` (`cargo`, Edition 2024) and Node.js `20+`:

```powershell
Set-Location tiktok-studio-lite
.\scripts\build_setup.ps1
```

For contributor workflow and test commands, see **[CONTRIBUTING.md](./CONTRIBUTING.md)** and **[SECURITY.md](./SECURITY.md)**.

## License

**[GPL-3.0-only](./LICENSE)** with preservation of legal notices and author attribution under GPL-3.0 Section 7(b) in **[NOTICE](./NOTICE)**. Copies and derivative works must keep `LICENSE` and `NOTICE` intact (and preserve the credit to `hayzeedsukacuking` and repository URL in any About/Legal screen they display), and comply with GPL-3.0 Sections 4–6. *(A link back to this repository in your project's README is appreciated as a courtesy, though not a license condition.)*

For an inventory of modules that reimplement TikTok LIVE Studio 1.41.2 protocols and behaviors for local interoperability, see **[docs/PROVENANCE.md](./docs/PROVENANCE.md)**.
