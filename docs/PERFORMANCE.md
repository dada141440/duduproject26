# Measuring Studio Lite performance

Use **Help > LIVE Diagnostics** to inspect capture, encoder and outgoing video statistics. Compare the same scene, frame rate, resolution and encoder over the same interval. Record which other apps are using the GPU. GPU utilization and encoder utilization are separate counters.

Include the editor, bridge, MediaSDK and browser processes when reporting memory. The application records memory pressure changes in `.userdata/memory.log`. Summed working sets can count shared pages multiple times. Private bytes measure committed memory and can include pages outside physical RAM.

**Smooth preview tests on Windows, 15 December 2026**

- After 1,000 switches between 960 x 540 and 396 x 704 preview buffers, the isolated test process had one GDI object, the same count as before the loop.
- Across 10,000 buffer reuse cycles, the preview pool retained at most four buffers totaling at most 8 MiB. This limit covers only the spare buffers.

The [buffer test](../crates/studio-app/src/win_preview/pool.rs) runs with `cargo test --workspace`. Run the [GDI test](../crates/studio-app/src/win_preview/win32.rs) separately on an interactive Windows desktop. It is marked `#[ignore]` because other tests in the same process can change the object count.

These checks leave long-session MediaSDK memory use and viewer playback unmeasured. For a live test, compare the process measurements above at regular intervals and watch the broadcast on a second device.

## Historical comparison (v1.0.0)

This chart predates the v1.6 series and cannot predict current resource usage.

![TikTok LIVE Studio vs Studio Lite Benchmark](../assets/benchmark-comparison.png)

*Measured: official TikTok LIVE Studio 1.41.2 vs Studio Lite 1.0.0 (see image footnote for hardware)*
