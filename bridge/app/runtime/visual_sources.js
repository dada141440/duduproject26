'use strict';

// 1.41.2 acknowledges ls_image.SetFile even when MediaSourceResetFile failed.
// Swap the source, not the layer: keep its canvas order, transform and filters intact.
// The caller serializes this with scene changes and other writes to the same layer.
async function replaceImageSource(callMediaSdk, target, path) {
  const previous = target.sourceId;
  const { sourceId } = await callMediaSdk('ls_source.CreateSource', {
    sourceType: 5, // SOURCE_TYPE_IMAGE
    sourceInfo: { imageInfo: { materialParam: { path, loop: true } } },
  });
  if (!sourceId || sourceId === '0') throw new Error('MediaSDK could not open the overlay image.');
  try {
    await callMediaSdk('ls_layer.UpdateLayerSource', {
      layerId: target.visualId, targetSourceId: sourceId,
    });
  } catch (err) {
    // DestorySource is the actual spelling in the SDK schema.
    await callMediaSdk('ls_source.DestorySource', { sourceIds: [sourceId] }).catch(() => {});
    throw err;
  }
  target.sourceId = sourceId;
  if (previous && previous !== '0' && previous !== sourceId) {
    await callMediaSdk('ls_source.DestorySource', { sourceIds: [previous] });
  }
}

// AddVisuals can partially succeed. Never re-add an attached ID or tear down
// successful siblings because another source was rejected.
async function attachVisuals(callMediaSdk, canvasInfo, usingLayoutScene, visualIds) {
  let remaining = visualIds;
  let layoutError;
  if (usingLayoutScene) {
    try {
      const result = await callMediaSdk('ls_layout.AddVisuals', { canvasInfo, visualIds });
      if (!result.failedVisualIds?.length) return null;
      const failed = new Set(result.failedVisualIds);
      remaining = visualIds.filter(id => failed.has(id));
    } catch (err) {
      layoutError = err;
      const current = await callMediaSdk('ls_layout.EnumVisuals', { canvasInfo }).catch(() => null);
      if (current?.visualInfos?.length) {
        const attached = new Set(current.visualInfos.map(v => v.visualId));
        remaining = visualIds.filter(id => !attached.has(id));
      }
    }
  }
  let errors = null;
  for (const id of remaining) {
    try {
      try {
        await callMediaSdk('ls_canvas.AddLayers', { canvasId: canvasInfo.canvasId, layerIds: [id] });
      } catch (first) {
        // A source that was created a moment ago is sometimes not ready for the canvas yet.
        if (/timed out|dispatch failed|IPC disconnected/.test(first.message)) throw first;
        await new Promise(resolve => setTimeout(resolve, 300));
        await callMediaSdk('ls_canvas.AddLayers', { canvasId: canvasInfo.canvasId, layerIds: [id] });
      }
    } catch (err) {
      errors ??= new Map();
      errors.set(id, layoutError ? new Error(`${layoutError.message}; ${err.message}`) : err);
    }
  }
  return errors;
}

// TikTok LIVE Studio 1.41.2: main-bundle.js IsInstallBonjour and
// 50362.1e1a3cba.js BytelinkVisual. The SDK can provide its own mDNS responder.
async function checkBonjour(callMediaSdk) {
  const result = await callMediaSdk('ls_bytelink.BonjourCheck', {}, 2500);
  return Boolean(result.bonjourCheck);
}

async function createMobileCast(callMediaSdk, visualUniAttr, payload = {}) {
  const protocol = Number(payload.protocol ?? 1);
  if (!Number.isInteger(protocol) || protocol < 0 || protocol > 3) {
    throw new Error('Select an iOS or Android screen casting mode in Properties.');
  }
  if (protocol === 1 && !await checkBonjour(callMediaSdk)) {
    throw new Error('AirPlay requires Bonjour. Open Mobile Cast Properties for the Apple download, then restart Studio Lite.');
  }
  // Use the official empty bytecast_config default, not forced server/USB flags.
  const optionConfigs = [{ castmateOptionType: 15, optionConfig: '{}' }];
  if (protocol === 2) {
    optionConfigs.push({
      castmateOptionType: 2,
      optionConfig: JSON.stringify({ set_audio_source: 3, mic_scale: payload.openMic ? payload.micScale ?? 0 : 0 }),
    });
  }
  const volume = Number(payload.volume);
  const monitorType = Number(payload.monitorType);
  return callMediaSdk('ls_bytelink.Create', {
    visualUniAttr,
    createParam: {
      castmateProtocolType: protocol,
      name: String(payload.castName || '').trim() || (protocol % 2 ? 'TTLiveStudioIOS' : 'TTLiveStudioAndroid'),
      format: 3, // PIXEL_FORMAT_NV12
      bufferType: 1, // AV_BUFFER_MEMORY
      latency: 100,
      optionConfigs,
      audioTrack: 1,
      audioSetting: {
        volume: Number.isFinite(volume) ? Math.max(0, Math.min(2, volume)) : 1,
        mute: Boolean(payload.muted),
        syncOffset: 0,
        monitorType: Number.isInteger(monitorType) ? monitorType : 3,
      },
    },
  });
}

module.exports = { attachVisuals, replaceImageSource, checkBonjour, createMobileCast };
