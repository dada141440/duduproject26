'use strict';

const { buildAudioSettingParam, normalizeAudioOptions, normalizeAecOption } = require('../protocol/stream_audio.js');

// Reapplying syncOffset, monitor routing or DSP during a visual change or
// fader drag can interrupt capture. The SDK accepts partial optional fields.
async function applyControls(callMediaSdk, entry) {
  const ch = entry.lastChannel;
  const settings = buildAudioSettingParam(ch);
  const previous = entry.appliedAudio;
  const delta = {};
  let changes;
  for (const key in settings) {
    if (settings[key] !== previous?.settingParam[key]) {
      (changes ??= {})[key] = settings[key];
    }
  }
  if (changes) delta.settingParam = changes;
  const next = { settingParam: settings };
  if (entry.isLyrax) {
    const options = normalizeAudioOptions(ch.ansOption, ch.agcOption);
    options.aecOption = normalizeAecOption(ch.aecOption);
    for (const key in options) {
      next[key] = options[key];
      if (options[key] !== previous?.[key]) delta[key] = options[key];
    }
  }
  if (!changes && delta.ansOption == null && delta.agcOption == null && delta.aecOption == null) return;
  await callMediaSdk('ls_audio.SetAudioUniAttr', { audioId: entry.audioId, audioUniAttr: delta });
  entry.appliedAudio = next;
}

async function releaseCapture(callMediaSdk, state, entry) {
  const audioId = entry.audioId;
  await callMediaSdk('ls_audio.StopAudioCapture', { audioId }).catch(() => {});
  await callMediaSdk('ls_audio.RemoveAudio', { audioId }).catch(() => {});
  state.rawAudioPeaks.delete(audioId);
}

async function openCapture(callMediaSdk, state, item, wantLyrax) {
  const { ch, normKind: kind, deviceId, device, usesDefault } = item;
  const app = kind === 'app';
  const audioUniAttr = {
    type: app ? 2 : 1, audioTrack: 1, device,
    settingParam: buildAudioSettingParam(ch), captureParam: {},
  };
  const create = async (isLyrax) => {
    const { audioId } = app
      ? await callMediaSdk('ls_audio.CreateAPPAudio', { audioUniAttr, excludePid: false })
      : await callMediaSdk('ls_audio.CreateWASAudio', {
          audioUniAttr, audioInputType: kind === 'speaker' ? 2 : 1, isLyrax,
        });
    if (!audioId || audioId === '0') throw new Error('Audio device could not be opened.');
    const entry = { audioId, kind, deviceId, usesDefault, isLyrax, requestedLyrax: wantLyrax, lastChannel: ch };
    try {
      await callMediaSdk('ls_audio.StartAudioCapture', { audioId });
      await applyControls(callMediaSdk, entry);
      return entry;
    } catch (err) {
      await releaseCapture(callMediaSdk, state, entry);
      throw err;
    }
  };
  try {
    return await create(wantLyrax);
  } catch (err) {
    if (!wantLyrax || !state.mediaSdkReady || state.shuttingDown) throw err;
    // Keep a working WASAPI fallback until the user changes device or DSP mode.
    return create(false);
  }
}

module.exports = { applyControls, openCapture, releaseCapture };
