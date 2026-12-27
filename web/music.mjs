// music.mjs: General MIDI instruments in a web page (SBK-14), one of the
// players `play ... with instrument` can have (SBK-12). The sounds are
// webaudio-tinysynth's (g200kg, Apache-2.0), which makes them all itself,
// so there is no sound bank to load. The page loads it only when a stack
// first plays an instrument: from xt-synth.js beside the page, or from the
// page itself in a standalone whose stack uses instruments.
//
// It has a MIDI file player too, but that rounds the tempo down to a whole
// number, so 90 beats a minute may play as 89. This reads the file and
// sends the synthesizer each message with its exact time.

/** Whether a stack's text plays instruments, so a standalone needs them. */
export function usesInstruments(text) {
  return /\bwith\s+instrument\b|\bfrom\s+soundbank\b|\bon\s+channel\b|\bplayPMD|\bperformMusicData\b/i.test(text);
}

/** Whether it may play with a sound bank, so a standalone needs BankMusic's
 *  module. */
export function usesSoundBanks(text) {
  return /\bfrom\s+soundbank\b|\bdefaultSoundBank\b|\.sf2\b/i.test(text);
}

let synthText = null;
let bankText = null;

/** The synthesizer's own text (tools/synth.mjs), to put in a standalone. */
export function synthModuleText(page = globalThis) {
  if (typeof XT_SYNTH_TEXT === "string" && XT_SYNTH_TEXT) return Promise.resolve(XT_SYNTH_TEXT);
  // A script element, as a page opened from disk may not fetch files.
  synthText ??= new Promise((done, fail) => {
    const script = page.document.createElement("script");
    script.src = "xt-synth.js";
    script.onload = () => done(page.xtSynthText);
    script.onerror = () => {
      synthText = null; // It may be there on the next try.
      script.remove();
      fail(new Error("the page's instruments, xt-synth.js, could not be loaded"));
    };
    page.document.head.append(script);
  });
  return synthText;
}

/** BankMusic's module as text: its license, then on the last line the
 *  module, gzipped and in base64 (tools/synth.mjs). */
export function bankModuleText(page = globalThis) {
  if (typeof XT_BANK_TEXT === "string" && XT_BANK_TEXT) return Promise.resolve(XT_BANK_TEXT);
  bankText ??= new Promise((done, fail) => {
    const script = page.document.createElement("script");
    script.src = "xt-soundbank.js";
    script.onload = () => done(page.xtSoundBankText);
    script.onerror = () => {
      bankText = null;
      script.remove();
      fail(new Error("the page's sound bank player, xt-soundbank.js, could not be loaded"));
    };
    page.document.head.append(script);
  });
  return bankText;
}

/** Quarter notes last this many microseconds until a file says otherwise. */
const DEFAULT_TEMPO = 500_000;

/**
 * A MIDI file's messages, each with its time in seconds, in order, and how
 * long the music lasts. Null if it isn't a MIDI file.
 */
export function readMidi(bytes) {
  const word = (at) => (bytes[at] << 8) | bytes[at + 1];
  const long = (at) => word(at) * 0x10000 + word(at + 2);
  const name = (at) => String.fromCharCode(...bytes.subarray(at, at + 4));
  const division = word(12);
  // Counting in film frames instead of quarter notes isn't read.
  if (bytes.length < 14 || name(0) !== "MThd" || division === 0 || division & 0x8000) return null;
  const events = [];
  let end = 0;
  let at = 8 + long(4);
  while (at + 8 <= bytes.length) {
    const stop = Math.min(bytes.length, at + 8 + long(at + 4));
    if (name(at) === "MTrk") end = Math.max(end, readTrack(bytes, at + 8, stop, events));
    at = stop;
  }
  // Tracks play together; what is at the same time keeps its order.
  events.sort((a, b) => a.tick - b.tick);
  let [tempo, tick, seconds] = [DEFAULT_TEMPO, 0, 0];
  const pass = (to) => {
    seconds += ((to - tick) * tempo) / division / 1e6;
    tick = to;
  };
  const messages = [];
  for (const e of events) {
    pass(e.tick);
    if (e.tempo) tempo = e.tempo;
    else messages.push({ at: seconds, message: e.message });
  }
  pass(end);
  return { messages, seconds };
}

/** One track's events, from `at` to `stop`; the tick it ends at. */
function readTrack(bytes, at, stop, events) {
  let [tick, status] = [0, 0];
  const number = () => {
    let value = 0;
    let byte;
    do {
      byte = bytes[at++];
      value = value * 128 + (byte & 0x7f);
    } while (byte & 0x80 && at < stop);
    return value;
  };
  while (at < stop) {
    tick += number();
    if (bytes[at] & 0x80) status = bytes[at++];
    if (status === 0xff) {
      const kind = bytes[at++];
      const length = number();
      if (kind === 0x2f) return tick;
      if (kind === 0x51) events.push({ tick, tempo: (bytes[at] << 16) | (bytes[at + 1] << 8) | bytes[at + 2] });
      at += length;
    } else if (status === 0xf0 || status === 0xf7) {
      const length = number();
      if (status === 0xf0) events.push({ tick, message: [0xf0, ...bytes.subarray(at, at + length)] });
      at += length;
    } else if (status >= 0x80) {
      const length = status >= 0xc0 && status < 0xe0 ? 1 : 2;
      events.push({ tick, message: [status, ...bytes.subarray(at, at + length)] });
      at += length;
    } else {
      return tick; // Not a track after all.
    }
  }
  return tick;
}

/** Messages go to the synthesizer this long before they are heard: a page
 *  that isn't in front has its timers slowed to one a second. */
const AHEAD_SECONDS = 1.3;
const LOOK_EVERY_MS = 200;

export class PageMusic {
  #synth;
  #timer = null;

  /** The page's synthesizer, or null where it can't make sounds. */
  static async start(page = globalThis, text = synthModuleText) {
    if (!page?.document || !(page.AudioContext ?? page.webkitAudioContext)) return null;
    try {
      if (!page.WebAudioTinySynth) {
        const script = page.document.createElement("script");
        script.textContent = await text(page);
        page.document.head.append(script);
      }
      return new PageMusic(new page.WebAudioTinySynth({ voices: 128 }));
    } catch {
      return null;
    }
  }

  constructor(synth) {
    this.#synth = synth;
  }

  /** Play a MIDI file's bytes in place of what plays; its length. */
  play(bytes, looping = false) {
    this.stop();
    const music = readMidi(bytes);
    if (!music) throw new Error("The music can't be played: it isn't MIDI data");
    const context = this.#synth.getAudioContext();
    // Asleep until the person has clicked in the page.
    if (context.state === "suspended") context.resume().catch(() => {});
    this.#synth.reset();
    let start = context.currentTime + 0.05;
    let next = 0;
    const look = () => {
      for (;;) {
        if (next === music.messages.length) {
          // A piece of no length would go round forever.
          if (!looping || !(music.seconds > 0)) return this.#rest();
          start += music.seconds;
          next = 0;
        }
        const { at, message } = music.messages[next] ?? {};
        if (!message) return this.#rest();
        if (start + at > context.currentTime + AHEAD_SECONDS) return;
        this.#synth.send(message, start + at);
        next += 1;
      }
    };
    this.#timer = setInterval(look, LOOK_EVERY_MS);
    look();
    return music.seconds;
  }

  #rest() {
    clearInterval(this.#timer);
    this.#timer = null;
  }

  stop() {
    this.#rest();
    const synth = this.#synth;
    for (let channel = 0; channel < 16; channel += 1) {
      synth.allSoundOff(channel);
      // Volumes and pans still to come, or they'd change the next music.
      for (const setting of [synth.chvol?.[channel]?.gain, synth.chmod?.[channel]?.gain, synth.chpan?.[channel]?.pan]) {
        setting?.cancelScheduledValues(0);
      }
    }
  }
}

/** The module makes this much sound at a time, in seconds. */
const PIECE_SECONDS = 0.25;
/** Notes ring on after the music's end, at most this long. */
const RINGING_SECONDS = 4;

/**
 * Music with the instruments of a SoundFont 2 bank (SBK-2, SBK-14): the
 * module crates/xt-synth, which is RustySynth (Nobuaki Tanaka, MIT), makes
 * the sound, and this has the browser play it, piece after piece.
 */
export class BankMusic {
  #x;
  #context;
  #bank = null;
  #timer = null;
  /** The pieces given to the browser and not yet over. */
  #pieces = new Set();

  /** @param {Uint8Array} module the module's bytes */
  static async start(module, page = globalThis) {
    const Context = page.AudioContext ?? page.webkitAudioContext;
    if (!Context) return null;
    const { instance } = await WebAssembly.instantiate(module, {});
    return new BankMusic(instance.exports, new Context());
  }

  constructor(exports, context) {
    this.#x = exports;
    this.#context = context;
  }

  /** Give the module bytes, then call it; an Error if it can't. */
  #give(bytes, call) {
    const at = this.#x.xtsb_input(bytes.length);
    // The memory may move with each call, so it is asked for each time.
    new Uint8Array(this.#x.memory.buffer).set(bytes, at);
    if (call() === 0) return;
    const problem = new Uint8Array(this.#x.memory.buffer, this.#x.xtsb_problem_ptr(), this.#x.xtsb_problem_len());
    throw new Error(new TextDecoder().decode(problem.slice()));
  }

  /** Play a MIDI file's bytes with a bank's in place of what plays; its length. */
  play(bytes, looping, bank) {
    this.stop();
    const music = readMidi(bytes);
    if (!music) throw new Error("The music can't be played: it isn't MIDI data");
    const old = this.#bank;
    if (!old || old.length !== bank.length || !old.every((b, i) => b === bank[i])) {
      this.#bank = null;
      this.#give(bank, () => this.#x.xtsb_bank());
      this.#bank = bank;
    }
    const context = this.#context;
    // Asleep until the person has clicked in the page.
    if (context.state === "suspended") context.resume().catch(() => {});
    const rate = context.sampleRate;
    this.#give(bytes, () => this.#x.xtsb_start(rate, looping ? 1 : 0));
    const frames = Math.round(rate * PIECE_SECONDS);
    const endless = looping && music.seconds > 0;
    let left = endless ? Infinity : Math.ceil((music.seconds + RINGING_SECONDS) / PIECE_SECONDS);
    let next = context.currentTime + 0.05;
    const look = () => {
      while (next < context.currentTime + AHEAD_SECONDS) {
        if (left === 0) return this.#rest();
        left -= 1;
        // Late, as after the computer slept: go on from now.
        next = Math.max(next, context.currentTime);
        this.#sound(frames, next);
        next += frames / rate;
      }
    };
    this.#timer = setInterval(look, LOOK_EVERY_MS);
    look();
    return music.seconds;
  }

  /** The next piece, to be heard at this time. */
  #sound(frames, at) {
    const from = this.#x.xtsb_render(frames);
    const samples = new Float32Array(this.#x.memory.buffer, from, frames * 2);
    const buffer = this.#context.createBuffer(2, frames, this.#context.sampleRate);
    buffer.copyToChannel(samples.slice(0, frames), 0);
    buffer.copyToChannel(samples.slice(frames), 1);
    const piece = this.#context.createBufferSource();
    piece.buffer = buffer;
    piece.connect(this.#context.destination);
    piece.onended = () => this.#pieces.delete(piece);
    this.#pieces.add(piece);
    piece.start(at);
  }

  #rest() {
    clearInterval(this.#timer);
    this.#timer = null;
  }

  stop() {
    this.#rest();
    for (const piece of this.#pieces) piece.stop();
    this.#pieces.clear();
  }
}
