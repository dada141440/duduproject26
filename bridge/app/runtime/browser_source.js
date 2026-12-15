'use strict';

const visuals = require('./visual_sources.js');

// Editor coordinates only: the browser viewport and the video sent to the SDK stay intact.
function visibleBrowserRect(image) {
  const size = image.getSize();
  const scale = Math.min(1, 480 / Math.max(size.width, size.height));
  const width = Math.max(1, Math.round(size.width * scale));
  const height = Math.max(1, Math.round(size.height * scale));
  const sample = scale === 1 ? image : image.resize({ width, height, quality: 'good' });
  const pixels = sample.toBitmap({ scaleFactor: 1 });
  if (pixels.length !== width * height * 4) return null;
  let left = width, top = height, right = 0, bottom = 0;
  for (let y = 0; y < height; y++) {
    const row = y * width * 4 + 3;
    let x = 0;
    while (x < width && pixels[row + x * 4] <= 12) x++;
    if (x === width) continue;
    left = Math.min(left, x);
    top = Math.min(top, y);
    bottom = y + 1;
    x = width - 1;
    while (pixels[row + x * 4] <= 12) x--;
    right = Math.max(right, x + 1);
  }
  return right === 0 ? [0, 0, 0, 0] : [left / width, top / height, right / width, bottom / height];
}

module.exports = function createBrowserSourceRuntime(ctx) {
  const {
    BROWSER_DEBUG_LOG_KEEP_BYTES,
    BROWSER_DEBUG_LOG_MAX_BYTES,
    BROWSER_PREVIEW_MIN_INTERVAL_MS,
    BROWSER_SOURCE_PARTITION,
    BrowserWindow,
    electron,
    app,
    appDir,
    buildBrowserVisibilityOverrideScript,
    buildVisualUniAttrFromLayer,
    callMediaSdk,
    clampBrowserSourceDimensions,
    deleteBrowserFrameFiles,
    fs,
    isAllowedBrowserNavigationUrl,
    isShuttingDown,
    isSolidOpaqueWhiteBgra,
    normalizeConsoleMessageArgs,
    path,
    redactInlineUrls,
    redactUrl,
    sanitizeBrowserLayerId,
    sanitizeBrowserUserAgent,
    sendEvent,
    serialize,
    state,
    truncateDebugLogBuffer,
    userDataDir,
    validateBrowserSourceUrl,
    webFrameMain,
  } = ctx;
  const checkShuttingDown =
    typeof isShuttingDown === 'function' ? isShuttingDown : () => false;

// 1x1 fully transparent PNG RGBA(0,0,0,0) so ls_image.Create succeeds immediately before first browser paint
const TRANSPARENT_1X1_PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAAC0lEQVR4nGNgAAIAAAUAAXpeqz8AAAAASUVORK5CYII=',
  'base64'
);

// One capture service per MediaSDK server, not per layer. An SDK restart
// invalidates the binding even when the editor and browser windows survive.
let capturePid;
async function bindCaptureService(pid) {
  const service = electron.webContents;
  if (capturePid === pid && service.isCaptureServiceAlive()) return;
  await new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error('Browser capture setup timed out')), 10000);
    try {
      service.setupCaptureService(pid, () => {
        clearTimeout(timer);
        resolve();
      });
    } catch (err) {
      clearTimeout(timer);
      reject(err);
    }
  });
  if (!service.isCaptureServiceAlive()) throw new Error('Browser capture service did not start');
  capturePid = pid;
}

function destroyBrowserSource(clientId, options = {}) {
  const deleteFiles = Boolean(options && options.deleteFiles);
  const rec = state.browserWindows.get(clientId);
  if (rec) {
    state.browserWindows.delete(clientId);
    if (rec.captureTimer) {
      clearInterval(rec.captureTimer);
      rec.captureTimer = null;
    }
    if (rec.flushTimer) {
      clearTimeout(rec.flushTimer);
      rec.flushTimer = null;
    }
    if (rec.previewTimer) {
      clearTimeout(rec.previewTimer);
      rec.previewTimer = null;
    }
    if (rec.readyTimer) {
      clearTimeout(rec.readyTimer);
      rec.readyTimer = null;
    }
    rec.pendingImage = null;
    rec.boundsImage = null;
    rec.lastPng = null;
    if (rec.native && !rec.win.isDestroyed()) {
      try {
        rec.win.webContents.stopCapture();
      } catch (err) {
        rec.logDebug(`stopCapture err=${String(err)}`);
      }
    }
    try {
      if (rec.win && !rec.win.isDestroyed()) {
        rec.win.destroy();
      }
    } catch {
      // Best-effort cleanup: window may already be tearing down.
    }
  }
  if (deleteFiles) {
    sendEvent('browser.status', { layerId: clientId, state: 'closed' });
    const frameDir = path.join(userDataDir, 'browser_frames');
    deleteBrowserFrameFiles(frameDir, clientId, (name, err) => {
      sendEvent('bridge.warn', {
        stage: 'browserSourceCleanup',
        layerId: clientId,
        message: `Failed deleting ${name}: ${String(err)}`,
      });
    });
  }
}

function destroyAllBrowserSources() {
  for (const cid of Array.from(state.browserWindows.keys())) {
    destroyBrowserSource(cid);
  }
}


async function createBrowserVisualLayer(layer, payload, canvasW, canvasH, fps) {
    const rawUrl = (payload && payload.url) || layer.sourceKey || '';
    const validUrl = validateBrowserSourceUrl(rawUrl);
    if (!validUrl) {
      throw new Error('Invalid browser source URL. Paste the full http:// or https:// overlay link.');
    }
    const clientId = String(layer.id || 'browser');
    destroyBrowserSource(clientId);

    const { width: bw, height: bh } = clampBrowserSourceDimensions(
      layer.sourceWidth,
      layer.sourceHeight
    );
    const bfps = Math.max(5, Math.min(60, Math.round(Number(layer.cameraFps) || fps || 30)));
    const muted = Boolean(payload && payload.muted);
    const customCss = String((payload && payload.customCss) || '').trim();

    const frameDir = path.join(userDataDir, 'browser_frames');
    fs.mkdirSync(frameDir, { recursive: true });
    const safeId = sanitizeBrowserLayerId(clientId);
    const slot0 = path.join(frameDir, `browser_${safeId}_0.png`);
    const slot1 = path.join(frameDir, `browser_${safeId}_1.png`);
    const latestPath = path.join(frameDir, `browser_${safeId}_latest.png`);
    const debugLogPath = path.join(frameDir, `browser_${safeId}_debug.log`);
    const logDebug = (msg) => {
        try {
          fs.appendFileSync(debugLogPath, `[${new Date().toISOString()}] ${msg}\n`);
          const st = fs.statSync(debugLogPath);
          if (st.size > BROWSER_DEBUG_LOG_MAX_BYTES) {
            const raw = fs.readFileSync(debugLogPath);
            const trimmed = truncateDebugLogBuffer(
              raw,
              BROWSER_DEBUG_LOG_MAX_BYTES,
              BROWSER_DEBUG_LOG_KEEP_BYTES
            );
            if (trimmed) {
              fs.writeFileSync(debugLogPath, trimmed);
            }
          }
        } catch {
          // Best-effort diagnostic logging; ignore I/O errors to avoid cascading failures.
        }
      };
      try {
        fs.writeFileSync(
          debugLogPath,
          `[${new Date().toISOString()}] init url=${redactUrl(validUrl)} size=${bw}x${bh}@${bfps} partition=${BROWSER_SOURCE_PARTITION}\n`
        );
      } catch {
        // Best-effort debug log initialization.
      }

      const openWindow = (offscreen) => new BrowserWindow({
        width: bw,
        height: bh,
        useContentSize: true,
        show: false,
        enableLargerThanScreen: true,
        skipTaskbar: true,
        frame: false,
        transparent: true,
        backgroundColor: '#00000000',
        webPreferences: {
          partition: BROWSER_SOURCE_PARTITION,
          offscreen,
          contextIsolation: true,
          nodeIntegration: false,
          // Preload only imports `webFrame`, which is supported in Electron sandboxed preloads.
          sandbox: true,
          backgroundThrottling: false,
          preload: path.join(appDir, 'browser_source_preload.js'),
        },
      });
      // LIVE Studio 1.41.2 main-bundle.js startCaptureBrowserWindow + 8504.a255e9e0.js
      // BrowserVisual. The token is Electron's local capability, never a page-provided path.
      const captureDll = path.resolve(appDir, '../../capture_service_client.dll');
      const plugin = path.join(appDir, 'electron/sdk/lib/MediaSDK_V2/plugins/browser_visual_source.dll');
      let win;
      let res;
      let uniAttr;
      if (typeof electron?.webContents.captureServiceName === 'function' &&
          fs.existsSync(captureDll) && fs.existsSync(plugin)) {
        win = openWindow(false);
        try {
          const token = electron.webContents.captureServiceName();
          if (!token || typeof win.webContents.startCapture !== 'function') {
            throw new Error('Capture service unavailable');
          }
          win.setContentSize(bw, bh);
          uniAttr = buildVisualUniAttrFromLayer(layer, canvasW, canvasH, fps, 8);
          res = await callMediaSdk('ls_browser.Create', {
            visualUniAttr: uniAttr,
            createParam: { token, captureDll, deviceId: win.webContents.id },
          });
          if (!res?.visualId || res.visualId === '0') throw new Error('No browser visual');
          await bindCaptureService(Number(state.mediaServerPid));
          win.webContents.on('capture_state_changed', (_event, code, status) => {
            logDebug(`capture status=${status} code=${code}`);
          });
          win.webContents.startCapture({
            width: bw, height: bh, pixel_format: 'ARGB', resolution_change_policy: 'ANY_WITHIN_LIMIT',
            audio: false, sample_rate: 8000, frames_per_buffer: 1024,
            buffer_type: 'SharedMemory', frame_rate: bfps,
          });
          logDebug('capture=native');
        } catch (err) {
          win.destroy();
          if (res?.visualId && res.visualId !== '0') {
            await callMediaSdk('ls_visual.Remove', { visualIds: [res.visualId] });
          }
          logDebug(`native capture unavailable: ${String(err)}`);
          win = null;
        }
      }
      const native = Boolean(win);
      if (!native) {
        // Legacy Lite installations can be repaired in Settings > Stream.
        logDebug('capture=compatibility');
        fs.writeFileSync(slot0, TRANSPARENT_1X1_PNG);
        fs.writeFileSync(latestPath, TRANSPARENT_1X1_PNG);
        uniAttr = buildVisualUniAttrFromLayer(layer, canvasW, canvasH, fps, 5);
        res = await callMediaSdk('ls_image.Create', {
          visualUniAttr: uniAttr,
          createParam: { materialParam: { path: slot0, size: { x: bw, y: bh }, loop: true } },
        });
        if (!res?.visualId || res.visualId === '0') throw new Error('No browser overlay visual');
        win = openWindow(true);
      }
      const { visualId } = res;
      // Windows constrains the initial bounds to the work area (e.g. 1080x1032
      // for a 1080x1920 source). Resize the offscreen viewport before navigation.
      if (!native) win.setContentSize(bw, bh);
      try {
        win.webContents.setBackgroundThrottling(false);
      } catch (e) {
        logDebug(`setBackgroundThrottling err=${String(e)}`);
      }
      win.webContents.on('console-message', (...args) => {
        const c = normalizeConsoleMessageArgs(...args);
        const safeSource = c.sourceId ? redactUrl(c.sourceId) : '';
        const loc = safeSource ? ` (${safeSource}:${c.line})` : c.line ? ` (line ${c.line})` : '';
        const safeMsg = redactInlineUrls(c.message).slice(0, 1024);
        logDebug(`console[${c.level}] ${safeMsg}${loc}`);
      });
      win.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
      win.webContents.on('will-navigate', (event, targetUrl) => {
        if (!isAllowedBrowserNavigationUrl(targetUrl)) {
          event.preventDefault();
          logDebug(`will-navigate blocked url=${redactUrl(targetUrl)}`);
        }
      });
      win.webContents.on('will-redirect', (event, targetUrl) => {
        if (!isAllowedBrowserNavigationUrl(targetUrl)) {
          event.preventDefault();
          logDebug(`will-redirect blocked url=${redactUrl(targetUrl)}`);
        }
      });
      win.webContents.on('render-process-gone', (_e, details) => {
        logDebug(`render-process-gone reason=${details && details.reason} exitCode=${details && details.exitCode}`);
      });
      win.webContents.on('did-fail-provisional-load', (_e, code, desc, failedUrl, isMainFrame) => {
        if (code === -3 && isMainFrame !== false) return;
        logDebug(
          `did-fail-provisional-load code=${code} desc=${desc} main=${isMainFrame !== false} url=${redactUrl(failedUrl)}`
        );
      });
      const rawSessionUa =
        (win.webContents.session && win.webContents.session.getUserAgent()) ||
        win.webContents.getUserAgent() ||
        '';
      const cleanUa = sanitizeBrowserUserAgent(rawSessionUa, app.getName());
      if (cleanUa) {
        win.webContents.setUserAgent(cleanUa);
      }
      if (!native) win.webContents.setFrameRate(bfps);
      win.webContents.setAudioMuted(muted);
      const rec = {
        win,
        native,
        visualId,
        sourceId: res.sourceId,
        slot: 1,
        lastPaintAt: 0,
        lastPreviewWriteAt: 0,
        paintInflight: false,
        paintCount: 0,
        readyToPaint: false,
        finishedLoadAt: 0,
        hadNonWhiteFrame: false,
        pendingImage: null,
        boundsImage: null,
        lastPng: null,
        flushTimer: null,
        previewTimer: null,
        captureTimer: null,
        readyTimer: null,
        url: validUrl,
        logDebug,
      };
      state.browserWindows.set(clientId, rec);

      const writePreviewLatest = (pngBuf) => {
        if (
          !pngBuf ||
          pngBuf.length === 0 ||
          checkShuttingDown() ||
          state.browserWindows.get(clientId) !== rec
        ) {
          return;
        }
        const tmpLatest = `${latestPath}.tmp`;
        try {
          fs.writeFileSync(tmpLatest, pngBuf);
          fs.renameSync(tmpLatest, latestPath);
          rec.lastPreviewWriteAt = Date.now();
        } catch (err) {
          logDebug(`preview write err=${String(err)}`);
        }
      };

      const schedulePreviewWrite = (pngBuf) => {
        const now = Date.now();
        const elapsed = now - rec.lastPreviewWriteAt;
        if (elapsed >= BROWSER_PREVIEW_MIN_INTERVAL_MS) {
          if (rec.previewTimer) {
            clearTimeout(rec.previewTimer);
            rec.previewTimer = null;
          }
          writePreviewLatest(pngBuf);
          return;
        }
        if (!rec.previewTimer) {
          rec.previewTimer = setTimeout(() => {
            rec.previewTimer = null;
            if (rec.lastPng && state.browserWindows.get(clientId) === rec) {
              writePreviewLatest(rec.lastPng);
            }
          }, BROWSER_PREVIEW_MIN_INTERVAL_MS - elapsed);
        }
      };

      // Measure only the latest frame, independently of video FPS. Only explicit
      // auto-crop needs a full-resolution PNG; selection never writes a file.
      let autoFit = Boolean(payload?.autoFitBounds);
      rec.setAutoFit = (enabled) => {
        if (autoFit === enabled) return;
        autoFit = enabled;
        rec.updateSampling();
      };
      let previousBounds;
      let sampling = false;
      const sampleBounds = async () => {
        if (!rec.readyToPaint || sampling || checkShuttingDown() || win.isDestroyed()) return;
        const pending = rec.boundsImage;
        if (!native && !pending) return;
        rec.boundsImage = null;
        sampling = true;
        try {
          const image = native ? await win.webContents.capturePage() : pending;
          if (!rec.captureTimer || state.browserWindows.get(clientId) !== rec || checkShuttingDown() || image.isEmpty()) return;
          const bounds = visibleBrowserRect(image);
          if (bounds && (!previousBounds || bounds.some((v, i) => v !== previousBounds[i]))) {
            previousBounds = bounds;
            sendEvent('browser.bounds', { layerId: clientId, bounds });
          }
          if (native && autoFit) {
            const sz = image.getSize();
            const frame = sz.width === bw && sz.height === bh ? image : image.resize({ width: bw, height: bh });
            writePreviewLatest(frame.toPNG());
          }
        } catch (err) {
          if (rec.captureTimer) logDebug(`browser bounds sample err=${String(err)}`);
        } finally {
          sampling = false;
        }
      };
      rec.updateSampling = () => {
        if (rec.captureTimer) clearInterval(rec.captureTimer);
        rec.captureTimer = null;
        rec.boundsImage = null;
        const interval = state.editorSampleMs ?? 250;
        if (interval > 0) {
          // Auto-fit drives crop changes. Keep the original cadence while active.
          rec.captureTimer = setInterval(sampleBounds, autoFit ? 250 : interval);
        }
      };
      rec.updateSampling();
      const minIntervalMs = Math.floor(1000 / bfps);
      const flushFrame = () => {
        if (checkShuttingDown() || rec.paintInflight || state.browserWindows.get(clientId) !== rec) {
          return;
        }
        if (!rec.pendingImage) return;
        const elapsed = Date.now() - rec.lastPaintAt;
        if (elapsed < minIntervalMs) {
          if (!rec.flushTimer) {
            rec.flushTimer = setTimeout(() => {
              rec.flushTimer = null;
              flushFrame();
            }, minIntervalMs - elapsed);
          }
          return;
        }
        // Backpressure before resize/PNG, not after. While the SDK is busy
        // retain just the most recent frame, never a queue of stale video.
        rec.paintInflight = true;
        serialize(async () => {
          if (checkShuttingDown() || state.browserWindows.get(clientId) !== rec) return;
          const { image, sz, tag } = rec.pendingImage;
          rec.pendingImage = null;
          rec.lastPaintAt = Date.now();
          const frame = sz.width === bw && sz.height === bh ? image : image.resize({ width: bw, height: bh });
          const png = frame.toPNG();
          if (!png.length || rec.lastPng?.equals(png)) return;
          rec.paintCount += 1;
          if (rec.paintCount <= 5 || rec.paintCount % 100 === 0) {
            logDebug(`${tag} #${rec.paintCount} ${sz.width}x${sz.height} bytes=${png.length}`);
          }
          const targetPath = rec.slot === 0 ? slot0 : slot1;
          await fs.promises.writeFile(targetPath, png);
          await visuals.replaceImageSource(callMediaSdk, rec, targetPath);
          rec.slot = 1 - rec.slot;
          rec.lastPng = png;
          schedulePreviewWrite(png);
        }).catch((err) => {
          if (state.browserWindows.get(clientId) !== rec) return;
          logDebug(`overlay update err=${String(err)}`);
          sendEvent('bridge.warn', { stage: 'browserSource', layerId: clientId, message: String(err) });
        }).finally(() => {
          rec.paintInflight = false;
          if (rec.pendingImage) flushFrame();
        });
      };

      const enqueueImageFrame = (image, tag) => {
        if (
          checkShuttingDown() ||
          !rec.readyToPaint ||
          state.browserWindows.get(clientId) !== rec ||
          !image ||
          image.isEmpty()
        ) {
          return;
        }
        try {
          const sz = image.getSize();
          if (
            !rec.hadNonWhiteFrame &&
            (rec.finishedLoadAt === 0 || Date.now() - rec.finishedLoadAt < 1200)
          ) {
            const bmp = image.toBitmap();
            if (isSolidOpaqueWhiteBgra(bmp, sz.width, sz.height)) {
              logDebug(`${tag} skipped initial solid-white flash ${sz.width}x${sz.height}`);
              return;
            }
          }
          rec.hadNonWhiteFrame = true;
          if (rec.captureTimer) rec.boundsImage = image;
          rec.pendingImage = { image, sz, tag };
          flushFrame();
        } catch (err) {
          logDebug(`enqueueImageFrame err=${String(err)}`);
        }
      };

      const enablePaintingOnceReady = () => {
        if (
          rec.readyToPaint ||
          checkShuttingDown() ||
          win.isDestroyed() ||
          state.browserWindows.get(clientId) !== rec
        ) {
          return;
        }
        rec.readyToPaint = true;
        if (native) return;
        try {
          win.webContents.startPainting();
        } catch (err) {
          logDebug(`startPainting err=${String(err)}`);
        }
      };

      win.webContents.on('dom-ready', () => {
        logDebug('dom-ready');
        if (!win.isDestroyed()) {
          win.webContents
            .executeJavaScript(buildBrowserVisibilityOverrideScript())
            .then((vis) => {
              if (vis && vis.error) {
                logDebug(`visibility override err=${vis.error}`);
              } else {
                logDebug(
                  `visibility before=${vis && vis.before} after=${vis && vis.after} hasFocus=${vis && vis.hasFocus}`
                );
              }
            })
            .catch((err) => {
              logDebug(`visibility override err=${String(err)}`);
            });
          const baseCssPromise = win.webContents
            .insertCSS(
              'html, body { background: transparent !important; background-color: transparent !important; overflow: hidden !important; }'
            )
            .catch((err) => {
              logDebug(`insertCSS err=${String(err)}`);
            });
          const customCssPromise = customCss
            ? win.webContents.insertCSS(customCss).catch((err) => {
                logDebug(`customCss err=${String(err)}`);
              })
            : Promise.resolve();
          Promise.all([baseCssPromise, customCssPromise]).finally(() => {
            enablePaintingOnceReady();
          });
        }
      });
      win.webContents.on('did-frame-finish-load', (_e, isMainFrame, frameProcessId, frameRoutingId) => {
        if (
          isMainFrame ||
          checkShuttingDown() ||
          win.isDestroyed() ||
          state.browserWindows.get(clientId) !== rec
        ) {
          return;
        }
        try {
          const frame =
            webFrameMain && typeof webFrameMain.fromId === 'function'
              ? webFrameMain.fromId(frameProcessId, frameRoutingId)
              : null;
          if (!frame || frame.isDestroyed()) return;
          const frameUrl = String(frame.url || '');
          if (!frameUrl.startsWith('http://') && !frameUrl.startsWith('https://')) return;
          const safeFrameUrl = redactUrl(frameUrl);
          logDebug(`subframe-finish-load url=${safeFrameUrl}`);
          frame
            .executeJavaScript(buildBrowserVisibilityOverrideScript())
            .then((vis) => {
              if (vis && vis.error) {
                logDebug(`subframe visibility err=${vis.error} url=${safeFrameUrl}`);
              } else {
                logDebug(
                  `subframe visibility before=${vis && vis.before} after=${vis && vis.after} hasFocus=${vis && vis.hasFocus} url=${safeFrameUrl}`
                );
              }
            })
            .catch((err) => {
              logDebug(`subframe visibility err=${String(err)} url=${safeFrameUrl}`);
            });
        } catch (err) {
          logDebug(`did-frame-finish-load err=${String(err)}`);
        }
      });
      win.webContents.on('did-finish-load', () => {
        logDebug(`did-finish-load url=${redactUrl(win.webContents.getURL())}`);
        rec.finishedLoadAt = Date.now();
        enablePaintingOnceReady();
        if (checkShuttingDown() || win.isDestroyed() || state.browserWindows.get(clientId) !== rec) {
          return;
        }
        if (rec.readyTimer) {
          clearTimeout(rec.readyTimer);
        }
        // Brief settle after did-finish-load so overlay SPA scripts / WebSockets can connect
        // before the UI marks the Browser Source as ready.
        rec.readyTimer = setTimeout(() => {
          rec.readyTimer = null;
          if (!checkShuttingDown() && !win.isDestroyed() && state.browserWindows.get(clientId) === rec) {
            sendEvent('browser.status', { layerId: clientId, state: 'ready' });
          }
        }, 450);
        if (native) return;
        win.webContents
          .capturePage()
          .then((img) => enqueueImageFrame(img, 'capturePage'))
          .catch((e) => logDebug(`capturePage err=${String(e)}`));
      });
      win.webContents.on('did-fail-load', (_e, code, desc, failedUrl, isMainFrame) => {
        if (code === -3 && isMainFrame !== false) return;
        const safeFailed = redactUrl(failedUrl || validUrl);
        logDebug(`did-fail-load code=${code} desc=${desc} main=${isMainFrame !== false} url=${safeFailed}`);
        if (isMainFrame !== false) {
          if (rec.readyTimer) {
            clearTimeout(rec.readyTimer);
            rec.readyTimer = null;
          }
          sendEvent('browser.status', { layerId: clientId, state: 'error' });
          sendEvent('bridge.warn', {
            stage: 'browserSource',
            layerId: clientId,
            message: `Browser source load failed (${code}: ${desc}). Check the overlay link and connection.`,
          });
        }
      });
      if (!native) {
        win.webContents.on('paint', (_evt, _dirty, image) => {
          enqueueImageFrame(image, 'paint');
        });
      }
      sendEvent('browser.status', { layerId: clientId, state: 'loading' });
      win.loadURL(validUrl).catch((e) => logDebug(`loadURL err=${redactInlineUrls(String(e))}`));

    return {
      visualId,
      sourceId: res.sourceId,
      effectiveType: native ? 8 : 5,
      backend: native ? 'ls_browser' : 'ls_image',
      method: native ? 'browser_native' : 'browser',
      windowParam: null,
      matchedLive: true,
      sourceWidth: bw,
      sourceHeight: bh,
      uniAttr,
    };
}

  return {
    destroyBrowserSource,
    destroyAllBrowserSources,
    createBrowserVisualLayer,
  };
};
