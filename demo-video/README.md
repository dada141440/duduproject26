# TikTok Rust Lite feature demo

This Remotion project produces a 72-second, 16:9 explainer in Indonesian with an Indonesian AI voice-over and authentic application screenshots.

## Preview and render

```powershell
npm.cmd run dev
npm.cmd run lint
npx.cmd remotion render src/index.ts TikTokRustLiteDemo out/TikTok-Rust-Lite-Feature-Demo-ID-Voiceover.mp4 --codec=h264 --crf=20 --pixel-format=yuv420p
```

The composition is `TikTokRustLiteDemo`. Edit scene text and timing in `src/DemoVideo.tsx`. The narration script and audio are in `public/audio/voiceover-id.txt` and `public/audio/voiceover-id.mp3`. Screenshot assets are in `public/screenshots`.

Remotion licensing terms: https://www.remotion.dev/docs/license
