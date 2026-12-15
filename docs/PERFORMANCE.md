# Measuring Studio Lite performance

Use **Help > LIVE Diagnostics** to inspect capture, encoder and outgoing video statistics. Compare the same scene, frame rate, resolution and encoder over the same interval. Record which other apps are using the GPU. GPU utilization and encoder utilization are separate counters.

Include the editor, bridge, MediaSDK and browser processes when reporting memory. The application records memory pressure changes in `.userdata/memory.log`. Summed working sets can count shared pages multiple times. Private bytes measure committed memory and can include pages outside physical RAM.

## Historical comparison (v1.0.0)

This chart predates the v1.6 series and cannot predict current resource usage.

![TikTok LIVE Studio vs Studio Lite Benchmark](../assets/benchmark-comparison.png)

*Measured: official TikTok LIVE Studio 1.41.2 vs Studio Lite 1.0.0 (see image footnote for hardware)*
