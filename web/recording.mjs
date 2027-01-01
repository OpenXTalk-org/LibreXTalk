// recording.mjs: recording sound in a web page (REC-1 to REC-6), the page's
// side of the recording library (crates/xt-record). The browser asks the
// person for the microphone, and only lets a page ask that came over https
// or from this computer.

const wire = (bytes, kind) => {
  let text = "";
  for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
  return kind + btoa(text);
};
const textWire = (text) => wire(new TextEncoder().encode(text), "t");

function recordingArguments(line) {
  const text = (code) => new TextDecoder().decode(Uint8Array.from(atob(code), (c) => c.charCodeAt(0)));
  return line ? line.split(",").map((one) => text(one.slice(1))) : [];
}

/** Samples (-1 to 1, one list for each channel) as a WAV file's bytes. */
export function wavFile(channels, rate, bits) {
  const size = bits / 8;
  const count = channels[0]?.length ?? 0;
  const length = count * channels.length * size;
  const view = new DataView(new ArrayBuffer(44 + length + (length % 2)));
  const word = (at, text) => [...text].forEach((c, i) => view.setUint8(at + i, c.charCodeAt(0)));
  word(0, "RIFF");
  view.setUint32(4, view.byteLength - 8, true);
  word(8, "WAVEfmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, channels.length, true);
  view.setUint32(24, rate, true);
  view.setUint32(28, rate * channels.length * size, true);
  view.setUint16(32, channels.length * size, true);
  view.setUint16(34, bits, true);
  word(36, "data");
  view.setUint32(40, length, true);
  let at = 44;
  for (let i = 0; i < count; i++) {
    for (const channel of channels) {
      const sample = Math.max(-1, Math.min(1, channel[i]));
      // 8-bit samples have their silence at 128.
      if (bits === 8) view.setUint8(at, Math.min(255, Math.round(sample * 128) + 128));
      else view.setInt16(at, Math.min(32767, Math.round(sample * 32768)), true);
      at += size;
    }
  }
  return new Uint8Array(view.buffer);
}

// Runs beside the page, so a busy script leaves no gaps in the sound.
const TAP = `registerProcessor("xt-tap", class extends AudioWorkletProcessor {
  process([input]) { if (input.length) this.port.postMessage(input.map((c) => c.slice())); return true; }
});`;

export class PageRecorder {
  #now = null;
  #page;

  constructor(page = globalThis) {
    this.#page = page;
  }

  /** Answer a call: its name and arguments, and the answer, as FGN-4. */
  async call(name, line) {
    switch (name) {
      case "startRecording":
        return textWire(await this.#start(...recordingArguments(line)));
      case "stopRecording": {
        const sound = await this.stop();
        return sound ? wire(sound, "b") : textWire("");
      }
      case "recordingTarget":
        return textWire(this.#now?.target ?? "");
      case "recordLoudness":
        return textWire(String(Math.round(100 * Math.min(1, this.#now?.loud ?? 0))));
      default:
        throw new Error(`${name} isn't a recording function`);
    }
  }

  /** Begin; gives why it can't, for the result (REC-4), or nothing. */
  async #start(file, clip, rate, channels, bits, input) {
    const { navigator, AudioContext } = this.#page;
    if (input?.trim().toLowerCase() === "none") return "The recordInput is none, so nothing is recorded";
    if (!navigator?.mediaDevices?.getUserMedia || !AudioContext) return "This page can't record: a browser allows it only for pages over https";
    const wanted = Number(channels) === 2 ? 2 : 1;
    let stream;
    try {
      // What browsers do for telephone calls spoils music.
      stream = await navigator.mediaDevices.getUserMedia({
        audio: { channelCount: wanted, echoCancellation: false, noiseSuppression: false, autoGainControl: false },
      });
    } catch (e) {
      if (e.name === "NotFoundError") return "can't record: no microphone was found";
      if (e.name === "NotAllowedError" || e.name === "SecurityError") return "The microphone isn't allowed: see this page's settings in the browser";
      return `can't record: ${e.message}`;
    }
    const context = new AudioContext();
    const now = {
      target: file ? `file\n${file}` : `clip\n${clip}`,
      stream,
      context,
      blocks: [],
      loud: 0,
      wanted,
      rate: Math.min(192000, Math.max(8000, Number(rate) || 22050)),
      bits: Number(bits) > 8 ? 16 : 8,
    };
    const heard = (block) => {
      now.blocks.push(block);
      let loud = 0;
      for (const sample of block[0]) loud = Math.max(loud, Math.abs(sample));
      // Falls slowly, so a script that looks now and then sees a peak.
      now.loud = Math.max(loud, now.loud * 0.9);
    };
    try {
      await context.resume();
      const source = context.createMediaStreamSource(stream);
      const tap = await this.#tap(context, wanted, heard);
      source.connect(tap);
      // Its output is silence, but a node that leads nowhere may not run.
      tap.connect(context.destination);
    } catch (e) {
      for (const track of stream.getTracks()) track.stop();
      await context.close();
      return `can't record: ${e.message}`;
    }
    this.#now = now;
    return "";
  }

  async #tap(context, channels, heard) {
    if (context.audioWorklet) {
      const url = URL.createObjectURL(new Blob([TAP], { type: "text/javascript" }));
      try {
        await context.audioWorklet.addModule(url);
        const tap = new this.#page.AudioWorkletNode(context, "xt-tap", { channelCount: channels, channelCountMode: "explicit" });
        tap.port.onmessage = (e) => heard(e.data);
        return tap;
      } catch {
        // A page with strict rules, or one from a file: the older way.
      } finally {
        URL.revokeObjectURL(url);
      }
    }
    const tap = context.createScriptProcessor(4096, channels, channels);
    tap.onaudioprocess = ({ inputBuffer: b }) => heard(Array.from({ length: b.numberOfChannels }, (_, c) => b.getChannelData(c).slice()));
    return tap;
  }

  /** End it, and give the WAV file's bytes, or null if there is no sound. */
  async stop() {
    const now = this.#now;
    if (!now) return null;
    this.#now = null;
    // The browser's recording sign goes out when its tracks stop.
    for (const track of now.stream.getTracks()) track.stop();
    const from = now.context.sampleRate;
    await now.context.close();
    const length = now.blocks.reduce((n, b) => n + b[0].length, 0);
    if (!length) return null;
    const channels = Array.from({ length: now.wanted }, (_, c) => {
      const all = new Float32Array(length);
      let at = 0;
      for (const block of now.blocks) {
        all.set(block[c] ?? block[0], at);
        at += block[0].length;
      }
      return all;
    });
    return wavFile(await this.#atRate(channels, from, now.rate), now.rate, now.bits);
  }

  /** The browser's own conversion to another number of samples a second. */
  async #atRate(channels, from, to) {
    if (from === to) return channels;
    const length = Math.max(1, Math.round((channels[0].length * to) / from));
    const offline = new this.#page.OfflineAudioContext(channels.length, length, to);
    const buffer = offline.createBuffer(channels.length, channels[0].length, from);
    channels.forEach((c, i) => buffer.copyToChannel(c, i));
    const source = offline.createBufferSource();
    source.buffer = buffer;
    source.connect(offline.destination);
    source.start();
    const done = await offline.startRendering();
    return channels.map((_, i) => done.getChannelData(i));
  }
}
