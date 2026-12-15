'use strict';

const capture = require('../runtime/audio_capture.js');

module.exports = function createAudioRpcHandlers(ctx) {
  const { callMediaSdk, state } = ctx;

  return {
  'mediasdk.setVisualAudio': async (params = {}) => {
    const clientId = String(params.clientId || '').trim();
    const entry = state.visualLayerMap.get(clientId);
    if (!entry || (!entry.sourceId && !entry.visualId)) {
      return { updated: false };
    }
    const volRaw = Number(params.volume);
    const volume = Number.isFinite(volRaw) ? Math.max(0, Math.min(2, volRaw)) : 1.0;
    const mute = Boolean(params.muted);
    const mtRaw = Number(params.monitorType);
    const monitorType = Number.isInteger(mtRaw) && mtRaw >= 0 && mtRaw <= 3 ? mtRaw : 3;
    if (entry.layer && entry.layer.payload) {
      entry.layer.payload.volume = volume;
      entry.layer.payload.muted = mute;
      entry.layer.payload.monitorType = monitorType;
    }
    const audioId = entry.sourceId || entry.visualId;
    await callMediaSdk('ls_audio.SetAudioUniAttr', {
      audioId,
      audioUniAttr: {
        audioTrack: 1,
        audioSubTrack: 1,
        audioSetting: {
          volume,
          mute,
          syncOffset: 0,
          monitorType,
        },
      },
    }).catch(async () => {
      if (entry.visualId && entry.visualId !== audioId) {
        await callMediaSdk('ls_audio.SetAudioUniAttr', {
          audioId: entry.visualId,
          audioUniAttr: {
            audioTrack: 1,
            audioSubTrack: 1,
            audioSetting: {
              volume,
              mute,
              syncOffset: 0,
              monitorType,
            },
          },
        });
      }
    });
    return { updated: true, audioId };
  },

  // Fast single audio fader / mute / ANS / AEC / balance / monitor update for OBS Audio Mixer
  'mediasdk.updateAudioChannel': async (params) => {
    const clientAid = String(params.id || '');
    const entry = state.audioChannelMap.get(clientAid);
    if (!entry || !state.mediaSdkReady) {
      return { updated: false };
    }
    // The fast mixer RPC omits device selection. Keep the user's latest settings
    // even if this device just disappeared and the SDK rejects the update.
    Object.assign(entry.lastChannel ??= {}, params);
    await capture.applyControls(callMediaSdk, entry);
    return { updated: true, audioId: entry.audioId };
  },

  // Poll real-time dB-normalized audio VU meter levels per client channel
  'mediasdk.getAudioPeaks': async () => {
    const now = Date.now();
    const peaks = {};
    for (const [clientAid, entry] of state.audioChannelMap.entries()) {
      const p = state.rawAudioPeaks.get(entry.audioId);
      if (p && now - p.updatedAt < 1200) {
        peaks[clientAid] = [p.left, p.right];
      } else {
        peaks[clientAid] = [0, 0];
      }
    }
    return { peaks };
  },

  };
};
