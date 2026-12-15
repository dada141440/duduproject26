use super::*;
use crate::app::memory_guard::{MemoryGuard, Pressure};
use std::sync::Mutex;

#[cfg(windows)]
mod surface;
#[cfg(windows)]
mod virtual_camera;
#[cfg(windows)]
pub(in crate::app) use virtual_camera::VirtualCamera;

pub(in crate::app) struct ActiveCanvasDrag {
    pub(in crate::app) layer_id: String,
    pub(in crate::app) handle: DragHandle,
    pub(in crate::app) last_bridge_push: Instant,
    pub(in crate::app) raw_layer: ObsLayer,
    pub(in crate::app) hit_uv: Rect,
    pub(in crate::app) cropping: bool,
}

#[derive(Debug, Clone, Default)]
pub(in crate::app) struct ActiveBoostHandle {
    pub(in crate::app) task_id: String,
    pub(in crate::app) end_time: i64,
}

pub(in crate::app) fn optimize_bridge_response_pids(resp: &Value) {
    let mut pids = Vec::with_capacity(2);
    for key in ["pid", "bridgePid", "mediaServerPid"] {
        if let Some(p) = resp[key].as_u64()
            && p > 0
            && p <= u32::MAX as u64
            && !pids.contains(&(p as u32))
        {
            pids.push(p as u32);
        }
    }
    if !pids.is_empty() {
        let _ = optimize_media_child_processes(&pids);
    }
}

pub(in crate::app) enum ProgramPreview {
    Single,
    Shared,
    Separate(Vec<ObsLayer>),
    OnAirOnly,
}

pub(in crate::app) struct PreviewJob {
    pub(in crate::app) capture_at: Instant,
    pub(in crate::app) repaint_on_publish: bool,
    pub(in crate::app) preview_gen: u64,
    pub(in crate::app) program_gen: u64,
    pub(in crate::app) canvas_w: i32,
    pub(in crate::app) canvas_h: i32,
    pub(in crate::app) target_phys_size: Option<(u32, u32)>,
    pub(in crate::app) surface: Option<PreviewSurface>,
    pub(in crate::app) userdata_dir: PathBuf,
    pub(in crate::app) layers: Vec<ObsLayer>,
    pub(in crate::app) program: ProgramPreview,
    pub(in crate::app) output_active: bool,
    pub(in crate::app) awaiting_scene: bool,
    pub(in crate::app) allow_mediasdk_snapshot: bool,
    pub(in crate::app) fast_scale: bool,
    pub(in crate::app) is_dragging: bool,
    pub(in crate::app) client_opt: Option<Arc<BridgeClient>>,
}

pub(in crate::app) struct ActiveTransitionAnim {
    pub(in crate::app) kind: SceneTransitionKind,
    pub(in crate::app) duration_ms: u32,
    pub(in crate::app) direction: i32,
    pub(in crate::app) color: [u8; 4],
    pub(in crate::app) target_program: bool,
    pub(in crate::app) from_texture: Option<TextureHandle>,
    pub(in crate::app) created_at: Instant,
    pub(in crate::app) started_at: Option<Instant>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct SnapshotTarget {
    surface: Option<PreviewSurface>,
    program: bool,
    generation: u64,
    size: (u32, u32),
}

// SDK snapshots can take seconds on a busy GPU. Keep one readback in flight,
// never a queue of them, and leave GDI, browser overlays and the other pane free.
struct SnapshotWorker {
    requests: mpsc::SyncSender<(Arc<BridgeClient>, SnapshotTarget)>,
    results: mpsc::Receiver<Option<ColorImage>>,
    pending: Option<SnapshotTarget>,
    showing: Option<SnapshotTarget>,
    last_request: Option<Instant>,
}

impl SnapshotWorker {
    fn spawn() -> Self {
        let (requests, rx) = mpsc::sync_channel::<(Arc<BridgeClient>, SnapshotTarget)>(1);
        let (tx, results) = mpsc::sync_channel(1);
        let _ = thread::Builder::new()
            .name("ttl-preview-snapshot".into())
            .spawn(move || {
                set_current_thread_below_normal();
                while let Ok((client, target)) = rx.recv() {
                    let (w, h) = target.size;
                    let image = client
                        .call(
                            "mediasdk.capturePreviewFrame",
                            json!({ "maxWidth": w, "maxHeight": h, "jpegQuality": 92 }),
                            Duration::from_millis(2200),
                        )
                        .ok()
                        .filter(|snap| snap["ok"] == true)
                        .and_then(|snap| {
                            load_image_file_to_color_image(
                                Path::new(snap["path"].as_str()?),
                                Some(target.size),
                            )
                        });
                    if tx.send(image).is_err() {
                        break;
                    }
                }
            });
        Self {
            requests,
            results,
            pending: None,
            showing: None,
            last_request: None,
        }
    }

    fn poll(&mut self, target: Option<SnapshotTarget>) -> Option<ColorImage> {
        if self.showing != target {
            self.showing = None;
        }
        let image = self.results.try_recv().ok()?;
        if self.pending.take() != target {
            return None;
        }
        if image.is_some() {
            self.showing = target;
        }
        image
    }

    fn request(&mut self, client: &Arc<BridgeClient>, target: SnapshotTarget, output_active: bool) {
        // Only the JPEG fallback incurs an SDK snapshot plus disk I/O.
        if output_active
            && self
                .last_request
                .is_some_and(|last| last.elapsed() < Duration::from_millis(125))
        {
            return;
        }
        if self.pending.is_none() && self.requests.try_send((client.clone(), target)).is_ok() {
            self.last_request = Some(Instant::now());
            self.pending = Some(target);
        }
    }
}

impl PreviewJob {
    // Only the preview target changes. Never resize the program canvas or encoder.
    fn limit_for_pressure(&mut self, pressure: Pressure) {
        if pressure == Pressure::Critical {
            self.target_phys_size = effective_preview_target_size(
                self.target_phys_size,
                self.canvas_w,
                self.canvas_h,
                960,
            );
        }
    }

    // Few CPU cores leave little room beside the game and encoder, so the editor copy is
    // kept small. The program canvas and encoder are never touched.
    fn limit_for_machine(&mut self, cores: usize) {
        if let Some(cap) = preview_cap_for_cores(cores) {
            self.target_phys_size = effective_preview_target_size(
                self.target_phys_size,
                self.canvas_w,
                self.canvas_h,
                cap,
            );
        }
    }

    fn snapshot_target(&self) -> SnapshotTarget {
        let program = !matches!(self.program, ProgramPreview::Single);
        SnapshotTarget {
            surface: self.surface,
            program,
            generation: if program {
                self.program_gen
            } else {
                self.preview_gen
            },
            // The job already carries the physical stage size and Eco cap.
            // A second, smaller limit here forces a blurry upscale on fallback.
            size: self.target_phys_size.unwrap_or_else(|| {
                effective_preview_target_size(
                    None,
                    self.canvas_w,
                    self.canvas_h,
                    crate::obs_model::MAX_PREVIEW_DIM,
                )
                .expect("positive canvas dimensions")
            }),
        }
    }

    fn on_air_layers(&self) -> Option<&[ObsLayer]> {
        match &self.program {
            ProgramPreview::Single | ProgramPreview::Shared => Some(&self.layers),
            ProgramPreview::Separate(layers) => Some(layers),
            ProgramPreview::OnAirOnly => None,
        }
    }

    fn compose_on_air(
        &self,
        cache: &mut PreviewImageCache,
        snapshots: &mut Option<SnapshotWorker>,
        #[cfg(windows)] reader: &mut surface::SurfaceReader,
    ) -> Option<ColorImage> {
        // While transmitting, never substitute an editor-only composite for Program.
        if self.output_active && self.client_opt.is_none() {
            return None;
        }
        let layers = self.on_air_layers();
        let mut compose = || {
            let layers = layers?;
            compose_local_obs_preview(
                self.canvas_w,
                self.canvas_h,
                layers,
                cache,
                self.target_phys_size,
                self.fast_scale,
                Some(&self.userdata_dir),
            )
        };
        // The SDK owns video frames and the complete filter stack. Do not
        // replace its canvas with an unfiltered GDI frame, even in Eco mode.
        let needs_canvas = self.output_active
            || layers.is_some_and(|layers| {
                layers.iter().any(|l| {
                    l.visible
                        && (matches!(
                            l.kind,
                            LayerKind::Camera
                                | LayerKind::Media
                                | LayerKind::MobileCast
                                | LayerKind::Browser
                        ) || l.filters.iter().any(|f| f.enabled)
                            || (matches!(l.kind, LayerKind::Window | LayerKind::Game)
                                && crate::obs_model::is_scrcpy_window(&l.payload)))
                })
            });
        // Do not publish a local frame missing native video during a scene resync.
        if needs_canvas && self.awaiting_scene && self.client_opt.is_none() {
            return None;
        }
        let local = if needs_canvas { None } else { compose() };
        let needs_snapshot = needs_canvas
            || (self.allow_mediasdk_snapshot
                && (layers.is_none()
                    || (!self.is_dragging
                        && local.as_ref().is_some_and(|r| r.needs_mediasdk_fallback))));
        if needs_snapshot && let Some(client) = &self.client_opt {
            let target = self.snapshot_target();
            // Publish shared GPU frames on this tick. Only the slow JPEG fallback
            // needs another thread and a later poll of its single pending result.
            #[cfg(windows)]
            if let Some(image) = reader.frame(target.surface, target.size) {
                return Some(image);
            }
            let worker = snapshots.get_or_insert_with(SnapshotWorker::spawn);
            let image = worker.poll(Some(target));
            worker.request(client, target, self.output_active);
            // Keep native video between captures, including transient readback failures.
            if needs_canvas || worker.showing.is_some() {
                return image;
            }
        } else if let Some(worker) = snapshots {
            worker.poll(None);
        }
        local.or_else(compose).map(|r| r.image)
    }
}

fn preview_cap_for_cores(cores: usize) -> Option<u32> {
    match cores {
        0 => None,
        1..=2 => Some(960),
        3..=4 => Some(1280),
        _ => None,
    }
}

type Frame = Arc<ColorImage>;

// One pending image per pane. Only swap pointers under the lock, never copy
// pixels, upload textures or wait on the UI thread from the renderer.
#[derive(Default)]
struct LatestFrames {
    preview: Option<(u64, Frame)>,
    program: Option<(u64, Frame)>,
}

impl LatestFrames {
    fn current(self, preview: u64, program: u64) -> (Option<Frame>, Option<Frame>) {
        let valid = |slot: Option<(u64, Frame)>, generation| {
            slot.filter(|(g, _)| *g == generation).map(|(_, img)| img)
        };
        (valid(self.preview, preview), valid(self.program, program))
    }
}

/// A frame the UI never picked up is replaced; its pixels can be reused when no pane
/// still shares them.
fn recycle_frame(old: Option<(u64, Frame)>) {
    if let Some(image) = old.and_then(|(_, frame)| Arc::into_inner(frame)) {
        recycle_frame_buffer(image.pixels);
    }
}

#[derive(Default)]
struct PreviewOutput {
    preview: Option<(u64, u64)>,
    program: Option<(u64, u64)>,
}

impl PreviewOutput {
    fn publish(
        &mut self,
        frames: &Mutex<LatestFrames>,
        image: ColorImage,
        preview_gen: Option<u64>,
        program_gen: Option<u64>,
    ) -> bool {
        let hash = preview_frame_fingerprint(&image);
        let preview = preview_gen.filter(|&g| self.preview != Some((g, hash)));
        let program = program_gen.filter(|&g| self.program != Some((g, hash)));
        if preview.is_none() && program.is_none() {
            // Unchanged screen: keep the buffer for the next frame.
            recycle_frame_buffer(image.pixels);
            return false;
        }
        let image = Arc::new(image);
        let mut pending = frames.lock().unwrap();
        // The panes share immutable pixels, not texture handles: transitions
        // can still retain one outgoing texture independently of the other.
        if let Some(g) = program {
            self.program = Some((g, hash));
            if preview.is_none() {
                recycle_frame(pending.program.replace((g, image)));
                return true;
            }
            recycle_frame(pending.program.replace((g, image.clone())));
        }
        if let Some(g) = preview {
            self.preview = Some((g, hash));
            recycle_frame(pending.preview.replace((g, image)));
        }
        true
    }
}

enum CacheCommand {
    Invalidate(String),
    ReleaseIdle,
}

pub(in crate::app) struct PreviewWorker {
    monitor: Option<MemoryGuard>,
    jobs: mpsc::SyncSender<PreviewJob>,
    paused: Arc<AtomicBool>,
    frames: Arc<Mutex<LatestFrames>>,
    cache_commands: mpsc::Sender<CacheCommand>,
}

impl PreviewWorker {
    pub(in crate::app) fn memory_constrained(&self) -> bool {
        self.monitor
            .as_ref()
            .is_some_and(|m| m.pressure() != Pressure::Normal)
    }

    pub(in crate::app) fn take_frames(
        &self,
        preview: u64,
        program: u64,
    ) -> (Option<Frame>, Option<Frame>) {
        let pending = std::mem::take(&mut *self.frames.lock().unwrap());
        pending.current(preview, program)
    }

    pub(in crate::app) fn invalidate_image(&self, path: &str) {
        let _ = self
            .cache_commands
            .send(CacheCommand::Invalidate(path.to_owned()));
    }

    pub(in crate::app) fn release_idle_cache(&self) {
        let _ = self.cache_commands.send(CacheCommand::ReleaseIdle);
    }

    pub(super) fn submit(&self, job: PreviewJob) {
        self.paused.store(false, Ordering::Release);
        // Bound queued work to one frame even when the GPU is saturated.
        let _ = self.jobs.try_send(job);
    }

    pub(super) fn pause(&self) {
        self.paused.store(true, Ordering::Release);
    }
}

pub(in crate::app) fn spawn_preview_worker(
    mut cache: PreviewImageCache,
    monitor: Option<MemoryGuard>,
    tx: mpsc::Sender<WorkerMsg>,
    egui_ctx: egui::Context,
) -> PreviewWorker {
    let (jobs, job_rx) = mpsc::sync_channel::<PreviewJob>(1);
    let frames = Arc::new(Mutex::new(LatestFrames::default()));
    let (cache_commands, commands) = mpsc::channel();
    let worker = PreviewWorker {
        monitor: monitor.clone(),
        jobs,
        frames: frames.clone(),
        cache_commands,
        paused: Arc::new(AtomicBool::new(false)),
    };
    let paused = worker.paused.clone();
    let _ = thread::Builder::new()
        .name("ttl-preview-worker".into())
        .spawn(move || {
            set_current_thread_below_normal();
            let mut snapshots = None;
            let mut output = PreviewOutput::default();
            type BoundsCacheVal = ((i32, i32, i32, i32), (u32, u32, u32, u32, u32, u32));
            let mut last_browser_bounds: HashMap<String, BoundsCacheVal> = HashMap::new();
            #[cfg(windows)]
            let mut reader = surface::SurfaceReader::default();
            let mut bounds_generation = None;
            let mut previous = Pressure::Normal;
            let cores = thread::available_parallelism().map_or(0, |n| n.get());
            let mut next_trim = Instant::now();
            loop {
                // Even a minimized editor can age out unused assets. The idle
                // timeout also drops the SDK reader without touching the UI.
                let job = match job_rx.recv_timeout(Duration::from_secs(2)) {
                    Ok(job) => Some(job),
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        #[cfg(windows)]
                        {
                            reader = surface::SurfaceReader::default();
                        }
                        snapshots = None;
                        if paused.load(Ordering::Acquire) {
                            crate::win_preview::clear_frame_buffers();
                            last_browser_bounds.clear();
                        }
                        None
                    }
                };
                for command in commands.try_iter() {
                    match command {
                        CacheCommand::Invalidate(path) => cache.invalidate_path(&path),
                        CacheCommand::ReleaseIdle => {
                            if paused.load(Ordering::Acquire) {
                                cache.trim_memory();
                                last_browser_bounds.clear();
                                trim_process_working_set();
                            }
                        }
                    }
                }
                let pressure = monitor
                    .as_ref()
                    .map_or(Pressure::Normal, MemoryGuard::pressure);
                // Age out stale scene variants even when Windows still has free RAM.
                let now = Instant::now();
                if pressure != previous || now >= next_trim {
                    cache.trim_inactive(pressure == Pressure::Critical);
                    next_trim = now
                        + Duration::from_secs(if pressure == Pressure::Normal { 30 } else { 10 });
                }
                previous = pressure;
                let Some(mut job) = job else { continue };
                if let Some(wait) = job.capture_at.checked_duration_since(Instant::now()) {
                    thread::sleep(wait);
                }
                if paused.load(Ordering::Acquire) {
                    continue;
                }
                job.limit_for_machine(cores);
                job.limit_for_pressure(pressure);
                let mut sent_any = false;
                let single = matches!(job.program, ProgramPreview::Single);
                let shared = matches!(job.program, ProgramPreview::Shared);
                if let Some(image) = job.compose_on_air(
                    &mut cache,
                    &mut snapshots,
                    #[cfg(windows)]
                    &mut reader,
                ) {
                    sent_any |= output.publish(
                        &frames,
                        image,
                        (single || shared).then_some(job.preview_gen),
                        (!single).then_some(job.program_gen),
                    );
                }
                if !single
                    && !shared
                    && !job.layers.is_empty()
                    && let Some(frame) = compose_local_obs_preview(
                        job.canvas_w,
                        job.canvas_h,
                        &job.layers,
                        &mut cache,
                        job.target_phys_size,
                        job.fast_scale,
                        Some(&job.userdata_dir),
                    )
                {
                    sent_any |= output.publish(&frames, frame.image, Some(job.preview_gen), None);
                }
                // A deleted browser must not leave its id in this worker forever.
                let generation = (job.preview_gen, job.program_gen);
                if bounds_generation != Some(generation) {
                    last_browser_bounds.clear();
                    bounds_generation = Some(generation);
                }
                let extra = match &job.program {
                    ProgramPreview::Separate(layers) => layers.as_slice(),
                    _ => &[],
                };
                let mut browsers = job
                    .layers
                    .iter()
                    .chain(extra)
                    .filter(|l| {
                        l.visible && l.kind == LayerKind::Browser && browser_auto_fit_enabled(l)
                    })
                    .peekable();
                if !job.is_dragging && browsers.peek().is_some() {
                    let mut changed_bounds = Vec::new();
                    for layer in browsers {
                        let path = browser_frame_latest_path(&job.userdata_dir, &layer.id);
                        let path_str = path.to_string_lossy();
                        if let Some(b) = cache.visible_content_bounds(path_str.as_ref()) {
                            let crop_key = (
                                layer.crop_left.round() as i32,
                                layer.crop_top.round() as i32,
                                layer.crop_right.round() as i32,
                                layer.crop_bottom.round() as i32,
                            );
                            if last_browser_bounds.get(&layer.id) != Some(&(crop_key, b)) {
                                last_browser_bounds.insert(layer.id.clone(), (crop_key, b));
                                changed_bounds.push(BrowserContentBounds {
                                    layer_id: layer.id.clone(),
                                    img_w: b.0,
                                    img_h: b.1,
                                    min_x: b.2,
                                    min_y: b.3,
                                    max_x: b.4,
                                    max_y: b.5,
                                });
                            }
                        }
                    }
                    if !changed_bounds.is_empty() {
                        let _ = tx.send(WorkerMsg::BrowserContentBoundsReady(changed_bounds));
                        sent_any = true;
                    }
                }

                if sent_any && job.repaint_on_publish {
                    egui_ctx.request_repaint();
                }
            }
        });
    worker
}

#[cfg(test)]
fn next_frames(worker: &PreviewWorker) -> LatestFrames {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let frames = std::mem::take(&mut *worker.frames.lock().unwrap());
        if frames.preview.is_some() || frames.program.is_some() {
            return frames;
        }
        assert!(Instant::now() < deadline, "no preview frame received");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn empty_preview_keeps_program_moving_in_both_orientations() {
    let (tx, _rx) = mpsc::channel();
    let mut cache = PreviewImageCache::default();
    let colors = [[19, 190, 71, 255], [200, 110, 77, 255]];
    for (i, rgba) in colors.into_iter().enumerate() {
        cache.put_original(
            format!("mem://program{i}"),
            image::RgbaImage::from_pixel(64, 64, image::Rgba(rgba)),
        );
    }
    let worker = spawn_preview_worker(cache, None, tx, egui::Context::default());
    for (w, h) in [(160, 90), (90, 160)] {
        for (i, rgba) in colors.into_iter().enumerate() {
            let layer = ObsLayer {
                kind: LayerKind::Image,
                image_path: format!("mem://program{i}"),
                width: w as f32,
                height: h as f32,
                ..Default::default()
            };
            worker.pause();
            worker.submit(PreviewJob {
                capture_at: Instant::now(),
                repaint_on_publish: true,
                preview_gen: 1,
                program_gen: 2,
                canvas_w: w,
                canvas_h: h,
                target_phys_size: None,
                surface: None,
                userdata_dir: PathBuf::new(),
                layers: Vec::new(),
                program: ProgramPreview::Separate(vec![layer]),
                output_active: false,
                awaiting_scene: false,
                allow_mediasdk_snapshot: true,
                fast_scale: true,
                is_dragging: false,
                client_opt: None,
            });
            let pending = next_frames(&worker);
            assert!(pending.preview.is_none());
            let (scene_gen, image) = pending.program.unwrap();
            assert_eq!(scene_gen, 2);
            assert_eq!(image.size, [w as usize, h as usize]);
            assert_eq!(image.pixels.last().unwrap().to_array(), rgba);
        }
    }
}

#[test]
fn shared_program_refreshes_after_preview_switch_even_for_a_static_frame() {
    let frames = Mutex::new(LatestFrames::default());
    let mut output = PreviewOutput::default();
    let frame = || ColorImage::new([90, 160], Color32::BLUE);
    output.publish(&frames, frame(), Some(1), Some(2));
    let (preview, program) = std::mem::take(&mut *frames.lock().unwrap()).current(1, 2);
    assert!(Arc::ptr_eq(&preview.unwrap(), &program.unwrap()));
    output.publish(&frames, frame(), Some(1), Some(3));
    let (preview, program) = frames.into_inner().unwrap().current(1, 3);
    assert!(preview.is_none());
    assert_eq!(program.unwrap().pixels[0], Color32::BLUE);
}

#[test]
fn slow_ui_displays_latest_frame_and_rejects_a_superseded_scene() {
    let frames = Mutex::new(LatestFrames::default());
    let mut output = PreviewOutput::default();
    let image = |value| ColorImage::new([8, 8], Color32::from_gray(value));
    output.publish(&frames, image(0), Some(4), Some(7));
    for value in 1..=100 {
        output.publish(&frames, image(value), Some(4), None);
    }
    let (preview, program) = frames.into_inner().unwrap().current(4, 8);
    assert_eq!(preview.unwrap().pixels[0], Color32::from_gray(100));
    assert!(program.is_none());
}

#[test]
fn critical_pressure_only_downscales_the_editor_and_preserves_a_smaller_eco_target() {
    for (w, h) in [(1920, 1080), (1080, 1920)] {
        let make_job = |target| PreviewJob {
            capture_at: Instant::now(),
            repaint_on_publish: true,
            preview_gen: 1,
            program_gen: 2,
            canvas_w: w,
            canvas_h: h,
            target_phys_size: Some(target),
            surface: None,
            userdata_dir: PathBuf::new(),
            layers: Vec::new(),
            program: ProgramPreview::OnAirOnly,
            output_active: false,
            awaiting_scene: false,
            allow_mediasdk_snapshot: true,
            fast_scale: false,
            is_dragging: false,
            client_opt: None,
        };
        let full = (w as u32, h as u32);
        for pressure in [Pressure::High, Pressure::Critical, Pressure::Normal] {
            let mut job = make_job(full);
            job.limit_for_pressure(pressure);
            let expected = if pressure == Pressure::Critical {
                (full.0 / 2, full.1 / 2)
            } else {
                full
            };
            assert_eq!(job.snapshot_target().size, expected);
            assert_eq!((job.canvas_w, job.canvas_h), (w, h));
        }
        let eco = (full.0 / 3, full.1 / 3);
        let mut job = make_job(eco);
        job.limit_for_pressure(Pressure::Critical);
        assert_eq!(job.snapshot_target().size, eco);
    }
}

#[test]
fn unavailable_capture_does_not_freeze_or_discard_other_sources() {
    let (tx, _rx) = mpsc::channel();
    let mut cache = PreviewImageCache::default();
    cache.put_original(
        "mem://visible".into(),
        image::RgbaImage::from_pixel(64, 64, image::Rgba([7, 210, 60, 255])),
    );
    let worker = spawn_preview_worker(cache, None, tx, egui::Context::default());
    for (generation, visible) in [(1, true), (2, false), (3, true)] {
        let layers = vec![
            ObsLayer {
                kind: LayerKind::Window,
                payload: json!({"hwnd":"0"}),
                ..Default::default()
            },
            ObsLayer {
                kind: LayerKind::Image,
                image_path: "mem://visible".into(),
                visible,
                ..Default::default()
            },
        ];
        worker.submit(PreviewJob {
            capture_at: Instant::now(),
            repaint_on_publish: true,
            preview_gen: generation,
            program_gen: 0,
            canvas_w: 160,
            canvas_h: 90,
            target_phys_size: Some((160, 90)),
            surface: None,
            userdata_dir: PathBuf::new(),
            layers,
            program: ProgramPreview::Single,
            output_active: false,
            awaiting_scene: false,
            allow_mediasdk_snapshot: true,
            fast_scale: true,
            is_dragging: false,
            client_opt: None,
        });
        let (scene_gen, image) = next_frames(&worker).preview.unwrap();
        assert_eq!(scene_gen, generation);
        assert_eq!(
            image.pixels[0].to_array(),
            if visible {
                [7, 210, 60, 255]
            } else {
                [11, 13, 17, 255]
            }
        );
    }
}
pub(in crate::app) fn spawn_audio_peaks_worker(
    inflight: Arc<AtomicBool>,
    tx: mpsc::Sender<WorkerMsg>,
) -> mpsc::SyncSender<Arc<BridgeClient>> {
    let (req_tx, req_rx) = mpsc::sync_channel::<Arc<BridgeClient>>(1);
    let _ = thread::Builder::new()
        .name("ttl-peaks-worker".into())
        .spawn(move || {
            let mut prev_nonzero = false;
            while let Ok(client) = req_rx.recv() {
                if let Ok(res) = client.call(
                    "mediasdk.getAudioPeaks",
                    json!({}),
                    Duration::from_millis(900),
                ) && let Some(obj) = res.get("peaks").and_then(Value::as_object)
                {
                    let mut map = HashMap::with_capacity(obj.len());
                    let mut any_nonzero = false;
                    for (k, v) in obj {
                        let l = v
                            .get(0)
                            .and_then(Value::as_f64)
                            .unwrap_or(0.0)
                            .clamp(0.0, 1.0) as f32;
                        let r = v
                            .get(1)
                            .and_then(Value::as_f64)
                            .unwrap_or(l as f64)
                            .clamp(0.0, 1.0) as f32;
                        if l > 0.0005 || r > 0.0005 {
                            any_nonzero = true;
                        }
                        map.insert(k.clone(), [l, r]);
                    }
                    if any_nonzero || prev_nonzero {
                        let _ = tx.send(WorkerMsg::AudioPeaksUpdated(map));
                    }
                    prev_nonzero = any_nonzero;
                }
                inflight.store(false, Ordering::SeqCst);
            }
        });
    req_tx
}

pub(in crate::app) struct ImageRequest {
    pub client: Option<Arc<BridgeClient>>,
    pub url: String,
    pub fallbacks: Vec<String>,
    pub gift_cache: Option<PathBuf>,
}

fn cached_gift(
    cache: &Path,
    url: &str,
    fetch: impl FnOnce() -> Option<Vec<u8>>,
) -> Option<ColorImage> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    // Renewed signatures on the same CDN asset must not force another download.
    let mut hash = DefaultHasher::new();
    url.split('?').next()?.hash(&mut hash);
    let file = cache.join(format!("{:016x}.img", hash.finish()));
    if let Ok(bytes) = std::fs::read(&file)
        && let Some(image) = decode_avatar_bytes_to_color_image(&bytes)
    {
        return Some(image);
    }
    let bytes = fetch()?;
    let image = decode_avatar_bytes_to_color_image(&bytes)?;
    if std::fs::create_dir_all(cache).is_ok() {
        let _ = std::fs::write(file, bytes);
    }
    Some(image)
}

#[test]
fn gift_cache_skips_download_on_reopen_and_does_not_cache_invalid_images() {
    let dir = std::env::temp_dir().join(next_unique_id("gift_cache"));
    let url = "https://p16-webcast.tiktokcdn.com/img/rose.webp";
    assert!(cached_gift(&dir, url, || Some(vec![0, 1, 2])).is_none());
    assert!(!dir.exists());
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(3, 3, image::Rgba([7, 30, 45, 255]))
        .write_to(&mut bytes, image::ImageFormat::WebP)
        .unwrap();
    let first = cached_gift(&dir, url, || Some(bytes.into_inner())).unwrap();
    let offline = cached_gift(&dir, &format!("{url}?expires=123"), || {
        panic!("already cached")
    })
    .unwrap();
    assert_eq!(first.pixels, offline.pixels);
    assert_eq!(offline.pixels[0].to_array(), [7, 30, 45, 255]);
    std::fs::remove_dir_all(dir).unwrap();
}

pub(in crate::app) fn spawn_avatar_worker(
    tx: mpsc::Sender<WorkerMsg>,
    egui_ctx: egui::Context,
) -> mpsc::SyncSender<ImageRequest> {
    let (req_tx, req_rx) = mpsc::sync_channel::<ImageRequest>(96);
    let shared_rx = Arc::new(std::sync::Mutex::new(req_rx));
    for idx in 0..3 {
        let worker_rx = Arc::clone(&shared_rx);
        let worker_tx = tx.clone();
        let worker_ctx = egui_ctx.clone();
        let _ = thread::Builder::new()
            .name(format!("ttl-avatar-worker-{idx}"))
            .spawn(move || {
                set_current_thread_below_normal();
                loop {
                    let next_item = match worker_rx.lock() {
                        Ok(guard) => guard.recv().ok(),
                        Err(_) => None,
                    };
                    let Some(ImageRequest {
                        client,
                        url,
                        fallbacks,
                        gift_cache,
                    }) = next_item
                    else {
                        break;
                    };
                    let fetch = || {
                        let res = client
                            .as_ref()?
                            .call(
                                "im.fetchAvatar",
                                json!({"url":url,"fallbackUrls":fallbacks}),
                                Duration::from_millis(12_000),
                            )
                            .ok()?;
                        if !res["ok"].as_bool()? {
                            return None;
                        }
                        decode_base64_bytes(res["pngBase64"].as_str()?)
                    };
                    let image = if let Some(cache) = gift_cache {
                        cached_gift(&cache, &url, fetch)
                    } else {
                        fetch().and_then(|bytes| decode_avatar_bytes_to_color_image(&bytes))
                    };
                    let response = if client.is_none() && image.is_none() {
                        WorkerMsg::GiftCacheMiss(url)
                    } else {
                        WorkerMsg::AvatarLoaded { url, image }
                    };
                    let _ = worker_tx.send(response);
                    worker_ctx.request_repaint();
                }
            });
    }
    req_tx
}

#[test]
fn small_machines_get_a_smaller_editor_preview() {
    assert_eq!(preview_cap_for_cores(2), Some(960));
    assert_eq!(preview_cap_for_cores(4), Some(1280));
    assert_eq!(preview_cap_for_cores(8), None);
    assert_eq!(preview_cap_for_cores(0), None);
}

#[test]
fn program_never_simulates_a_live_overlay_when_sdk_is_missing() {
    let mut cache = PreviewImageCache::default();
    cache.put_original(
        "mem://logo".into(),
        image::RgbaImage::from_pixel(64, 64, image::Rgba([7, 210, 60, 255])),
    );
    let mut job = PreviewJob {
        capture_at: Instant::now(),
        repaint_on_publish: false,
        preview_gen: 1,
        program_gen: 1,
        canvas_w: 160,
        canvas_h: 90,
        target_phys_size: Some((160, 90)),
        surface: None,
        userdata_dir: PathBuf::new(),
        layers: vec![ObsLayer {
            kind: LayerKind::Image,
            image_path: "mem://logo".into(),
            visible: true,
            ..Default::default()
        }],
        program: ProgramPreview::Single,
        output_active: true,
        awaiting_scene: false,
        allow_mediasdk_snapshot: true,
        fast_scale: true,
        is_dragging: false,
        client_opt: None,
    };
    let mut snapshots = None;
    #[cfg(windows)]
    let mut reader = surface::SurfaceReader::default();
    let mut frame = |j: &PreviewJob| {
        j.compose_on_air(
            &mut cache,
            &mut snapshots,
            #[cfg(windows)]
            &mut reader,
        )
    };
    assert!(frame(&job).is_none());
    job.output_active = false;
    assert!(frame(&job).is_some());
}
