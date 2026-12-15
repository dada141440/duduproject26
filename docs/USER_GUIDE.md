# Studio Lite user guide

## Workspace and sources

- **One-Click Installer & Updates**: Single `.exe` setup with Start Menu, Desktop shortcut, and in-app engine updates.
- **Direct TikTok Login**: Sign in via QR Code, Official Browser, or Session Import (no Stream Key).
- **OBS Workspace & HD Icons**: Multi-layer canvas, 5-dock layout, Studio Mode, scene import (OBS Studio / Streamlabs Desktop / `.overlay`), filters, custom hotkeys, and 4x4 SSAA HD icons.
- **Scene Transitions**: Preview up to 60 FPS and native MediaSDK GPU transitions (`Cut`, `Fade`, `Slide`, `Swipe`, `Fade to Color`).
- **View**: toggle Preview, Grid or Eco Mode. Grid visibility is saved across launches. Show or hide **Live Feed** under **Docks**.
- **Live Feed & Alert Box**: Chat, gifts, follows, shares, likes, joins, host replies and avatars appear as plain messages. The on-screen Alert Box has separate styling and sound settings.
- **Live Feed → Settings → Custom CSS**: Try **Tactical HUD** for a framed ribbon, or **Standard** to clear all styling. Preview changes before **Apply**. The dock and pop-out share the saved style. Native CSS supports `.username { color: #57c7ff; }`, `.message { font-size: 14px; }`, `.avatar { width: 32px; }`, `.card` background, color, radius and border width, and event accents such as `.join { border-color: #2e769a; }`. Use `:root` for `--ribbon`, `--inner-border`, `--avatar-brackets` and `--corner-bars`. Browser stylesheets and scripts are not supported.
- **Host notices**: TikTok LIVE notices, moderation dialogs and brief alerts appear in the main window, not in the Alert Box. Lite displays the text TikTok sends, not predictions based on chat. Some messages may lack display text or require the official app for details or appeals. If you capture the entire display, keep Studio Lite off that display to avoid sharing private notices.
- **Media Source**: Add local video or audio with **Sources > + > Media Source > Browse**. Video initially fits the canvas without stretching. Use Properties to change the file, volume, mute, loop or hardware decoding.
- **Microphones**: New microphones and the default Mic/Aux use mono so a single input reaches both ears. For an existing custom microphone that only plays on one side, enable **Downmix to Mono** in its Filters and center **Balance** at `0.00` in **Settings > Audio > Open Advanced Audio Properties**. Disable mono for a stereo microphone.
- **Browser Source**: native transparent web video and overlays for SociaBuzz, Saweria, StreamElements and custom URLs. New landscape and portrait sources use Full HD at the profile frame rate (up to 60 FPS). Existing sources keep their settings; adjust width, height and FPS in Properties.
- **Auto-Sync & Dynamic Resize**: Low-latency ABR, automatic delay resync, and live game resize sync.
- **Smooth Preview & Gaming**: configurable preview frame rate, low-latency NVENC, EcoQoS bypass, auto-default Windows audio, local recording, Game tags, and Boost Cards.
- **Preview sharpness**: **Scale to Window** fits the canvas into the available panel. For small text, turn off Eco Mode and select **View > Actual Size (100%)**. Middle-drag to pan. The editor limits the long edge to 1280 pixels with 3–4 available CPU threads or 960 with 1–2. Critical memory pressure also limits preview to 960 pixels. These limits and zoom do not change recording or LIVE resolution.

## Source controls

- **Game Capture / Window Capture**: separate audio is off for each new source. Leave it off if Desktop Audio already captures the app. For independent volume, enable **Capture Game Audio** or **Capture Window Audio** and mute Desktop Audio if it captures the same sound. Existing mixer channels are preserved.
- **Camera / Video Capture Device**: select a camera and a supported 720p or 1080p mode at 30 or 60 FPS. Start with 720p30 if the camera is busy or the driver rejects a mode.
- **Position and aspect ratio**: right-click a source or open Properties. Lock position (`L`) pins the top-left corner. Lock aspect ratio keeps width and height proportional. The locks are independent.
- **Viewer Wishes**: install the Gift catalog in **Tools > Extension Hub** and restart Studio Lite. Open **Tools > Viewer Wishes > + Add**. Gift images are cached as needed; uncheck **Download Gift images** for text only. **All** combines the [downloaded catalog](https://github.com/WaGi-Coding/tiktok-gift-ids), [additional Gifts](https://www.eulerstream.com/docs/tiktok-gifts-list) and TikTok's current response. **TikTok** filters to Gifts reported for your session; **Refresh** updates prices and availability. Search by name or ID and select 2–6 different Gifts. Set an action for each, then choose **Start now** while LIVE. This local overlay counts matching Gifts including combo increments. **Stop & reset** ends the round.

## Mobile Casting (Optional)

iOS and Android screen casting (wireless AirPlay/Android Wireless and wired USB) is an optional add-on in **Tools > Extension Hub**. Restart Studio Lite after installation to enable casting. Downloading it adds an additional ~6.5 MB pack from TikTok's official CDN (verified with both in-archive MD5 and Windows Authenticode before commit). For wired USB casting, the **Install USB Driver (1x)** button re-verifies the bundled driver installer's recorded MD5 and Authenticode signature before installing the USB driver once with Windows administrator permission (UAC), so subsequent launches do not prompt for admin.

For **iOS Wireless (AirPlay)**, add Mobile Cast to the active scene and leave it visible. In iPhone Control Center, open **Screen Mirroring** and select the exact receiver name shown in Properties (`TTLiveStudioIOS` for new sources). A PC on Ethernet and a phone on Wi-Fi can share a local network. Guest Wi-Fi or isolated clients can prevent discovery. If Studio Lite reports that Bonjour is missing, use the Apple link in Properties and restart Lite. Use only one active phone receiver at a time.

## Troubleshooting

- **Profile recovery**: if Studio Lite cannot parse your profile, it saves the original as `obs_studio_profile.corrupt-*.json` beside the profile in `.userdata` before starting with defaults. If the original cannot be read or backed up, saving is disabled for that session. Check folder permissions and free space, then restart.
- **Preview looks fine but viewers see flicker or a black screen**: open **Help > LIVE Diagnostics** as soon as it happens, then **Copy report**. Paste the report and describe what viewers saw. The last 20 polls stay in memory after you stop, until your next LIVE or app exit. Nothing is uploaded automatically. Screen checks cover Game, Window and Display Capture from the preceding poll; missing textures are different from unknown results. Encoder and network counters cannot confirm what viewers saw.

- **Web video is choppy on an older install**: keep **Install TikTok LIVE core engine if needed** checked during Setup. Alternatively, when not live or recording, choose **Settings > Stream > Check Update > Repair Browser Source** if offered. This adds native browser capture without removing Mobile Casting. Set the source FPS to match your stream; try 30 FPS on slower PCs. Minimizing Lite pauses the editor preview, not the output.
- **Browser Source overlay (SociaBuzz / Saweria / Mediashare) does not trigger or stays blank**:
  - Add **Browser** under Sources and paste the full provider overlay URL, not the dashboard URL. A transparent overlay is normal between events. In Studio Mode, transition the scene to Program before sending a test from the provider.
  - Selection handles follow the visible overlay, not the transparent page margins. When the overlay is empty, select it in **Sources**. This does not crop the next alert.
  - If a previous crop cuts off part of an alert, click **Reset Border** in Properties. Leave **Auto-fit border to content** off for changing animations.
  - Click **Refresh Cache** in the Browser Source properties panel and trigger a test alert.
  - Inspect `.userdata/browser_frames/browser_<layer_id>_debug.log` (URL query tokens are automatically redacted).
- **"Streaming engine failed to connect" on startup**:
  - Close any running official TikTok LIVE Studio instance or leftover `MediaSDK_Server.exe` process, then relaunch Studio Lite.
- **Engine download rejected by Authenticode / integrity check**:
  - Studio Lite verifies every downloaded `.exe` and `.dll` with MD5 and Windows Authenticode (`WinVerifyTrust`) before running or committing files. Ensure Windows Root Certificates are up to date and retry the download on a clean network connection.
- **USB Mobile Casting driver fails integrity check**:
  - Reinstall the optional Mobile Casting add-on in **Tools > Extension Hub** and restart Studio Lite so fresh MD5 and Authenticode signer records are available in `.mobile_cast_installed`.
