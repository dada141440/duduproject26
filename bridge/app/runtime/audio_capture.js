'use strict';

const {
  buildAudioSettingParam,
  normalizeAudioOptions,
  normalizeAecOption,
  ansOptionToSpeexSuppressDb,
} = require('../protocol/stream_audio.js');

// AUDIO_FILTER_SPEEX_NOISE_SUPPRESS = 1 (speex_noise_suppress_audio_filter.dll).
// Primary microphones use Lyrax neural AINR (`isLyrax: true` + `ansOption`), while secondary or
// fallback non-Lyrax WASAPI microphones attach Speex stationary fan/hiss noise suppression.
const AUDIO_FILTER_SPEEX_NOISE_SUPPRESS = 1;

async function detachSpeexFilter(callMediaSdk, entry) {
  const filterId = entry.speexFilterId;
  if (!filterId) return;
  entry.speexFilterId = '';
  entry.appliedSpeexDb = 0;
  await callMediaSdk('ls_audio.RemoveFilter', {
    audioId: entry.audioId,
    filterId,
  }).catch(() => {});
  await callMediaSdk('ls_audiofilter.Remove', { filterId }).catch(() => {});
}

async function syncSpeexFilter(callMediaSdk, entry, ch) {
  const desiredDb =
    entry.kind === 'mic' && !entry.isLyrax ? ansOptionToSpeexSuppressDb(ch.ansOption) : 0;
  if (desiredDb >= 0) {
    if (entry.speexFilterId) {
      await detachSpeexFilter(callMediaSdk, entry);
    }
    return;
  }
  if (!entry.speexFilterId) {
    try {
      const created = await callMediaSdk('ls_audiofilter.Create', {
        filterType: AUDIO_FILTER_SPEEX_NOISE_SUPPRESS,
        audioFilter: {
          enable: true,
          speexNoiseSuppressFilter: { suppressLevel: desiredDb },
        },
      });
      const filterId = created && created.filterId ? String(created.filterId) : '';
      if (!filterId || filterId === '0') return;
      await callMediaSdk('ls_audio.AddFilter', {
        audioId: entry.audioId,
        filterId,
      });
      entry.speexFilterId = filterId;
      entry.appliedSpeexDb = desiredDb;
    } catch {
      // Keep raw microphone capture alive if the audio filter plugin rejects an exotic sample format.
    }
    return;
  }
  if (entry.appliedSpeexDb !== desiredDb) {
    await callMediaSdk('ls_audiofilter.SetAudioFilter', {
      filterId: entry.speexFilterId,
      audioFilter: {
        enable: true,
        speexNoiseSuppressFilter: { suppressLevel: desiredDb },
      },
    })
      .then(() => {
        entry.appliedSpeexDb = desiredDb;
      })
      .catch(() => {});
  }
}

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
  if (changes || delta.ansOption != null || delta.agcOption != null || delta.aecOption != null) {
    await callMediaSdk('ls_audio.SetAudioUniAttr', { audioId: entry.audioId, audioUniAttr: delta });
    entry.appliedAudio = next;
  }
  await syncSpeexFilter(callMediaSdk, entry, ch);
}

async function releaseCapture(callMediaSdk, state, entry) {
  const audioId = entry.audioId;
  await detachSpeexFilter(callMediaSdk, entry);
  // Verified against ls_audio.StopAudioCapture.Request in mediasdk_proto.json: field 1 is audioCaptureId.
  if (entry.audioCaptureId) {
    await callMediaSdk('ls_audio.StopAudioCapture', {
      audioCaptureId: entry.audioCaptureId,
    }).catch(() => {});
  }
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
    const entry = {
      audioId, audioCaptureId: '', kind, deviceId, usesDefault,
      isLyrax, requestedLyrax: wantLyrax, lastChannel: ch,
      speexFilterId: '', appliedSpeexDb: 0,
    };
    try {
      const capResp = await callMediaSdk('ls_audio.StartAudioCapture', { audioId });
      if (capResp && capResp.audioCaptureId) {
        entry.audioCaptureId = String(capResp.audioCaptureId);
      }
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
