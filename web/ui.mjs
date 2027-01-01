// ui.mjs: the browser host's dialogs and message box, built on the HTML
// <dialog> element. Each method returns a promise that settles when the
// person answers, so the script waits without blocking the page.

export class PageUi {
  /**
   * `consoleElement` is the page's Console: notes, errors, warnings. What
   * `put` shows goes to the Message Box palette on the screen (MSG-3);
   * `puts` keeps it too, newest last, for tests and debugging.
   */
  constructor(consoleElement) {
    this.console = consoleElement;
    this.puts = [];
    // In a native app with a system window per stack (STA-17), dialogs
    // show in the front stack's window, not in this page's, which may be
    // hidden behind it: `home` gives that window's document. `onModal` is
    // told the window a dialog opens in, and null when it closes, so the
    // other windows wait for it, as an app-modal dialog makes them.
    this.home = null;
    this.onModal = null;
  }

  /** A line in the Console: `kind` is "note", "error", or "warning". */
  log(text, kind = "note") {
    if (!this.console) return;
    const line = document.createElement("div");
    line.className = `message ${kind}`;
    line.textContent = text;
    this.console.append(line);
    // Scroll the Console itself to the new line, never the page:
    // `scrollIntoView` would move the whole page on every line.
    this.console.scrollTop = this.console.scrollHeight;
  }

  /** Load the page again (QIT-3). */
  reload() {
    location.reload();
  }

  /**
   * A warning from the engine (WRN-1), such as reading a chunk that
   * doesn't exist: in the Console, with where it happened.
   */
  warn(w) {
    // IDE-19: File > Show Warnings is off.
    if (this.showsWarnings === false) return;
    const where = [w.handler && `in ${w.handler}`, w.line && `line ${w.line}`].filter(Boolean).join(", ");
    this.log(`Warning: ${w.message}${where ? ` (${where})` : ""}`, "warning");
  }

  /**
   * `beep` (SND-1): a short tone, `times` times, with Web Audio. Browsers
   * allow sound only after the person has interacted with the page; before
   * that, the beep is silent.
   */
  beep(times = 1) {
    try {
      if (!this.#audioContext()) return;
      const now = this.audio.currentTime;
      for (let i = 0; i < Math.min(times, 10); i++) {
        const start = now + i * 0.2;
        const tone = this.audio.createOscillator();
        const gain = this.audio.createGain();
        tone.frequency.value = 880;
        gain.gain.setValueAtTime(0.15, start);
        gain.gain.exponentialRampToValueAtTime(0.001, start + 0.12);
        tone.connect(gain).connect(this.audio.destination);
        tone.start(start);
        tone.stop(start + 0.13);
      }
    } catch {
      // No sound available: a beep is only a courtesy.
    }
  }

  /**
   * `play` (SND-2): a WAV with Web Audio, any other file (MP3, AAC, Ogg;
   * AIFF in Safari) in an `<audio>` element. SND-12: an element takes about
   * a tenth of a second to start, so of notes played one after another most
   * were stopped by the next before they were heard; Web Audio starts at
   * once. Like the beep, a sound is silent until the person has used the
   * page. `done` is called when it ends, is stopped, or can't play.
   */
  play({ data, type, looping }, done) {
    this.stopSound();
    data = playableWav(data);
    const loop = looping === true || looping === "true";
    let finished = false;
    const sound = { stop: null };
    sound.finish = () => {
      if (finished) return;
      finished = true;
      if (this.sound === sound) this.sound = null;
      done();
    };
    this.sound = sound;
    const samples = wavSamples(data);
    const context = samples && this.#audioContext();
    if (!context) return this.#playElement(sound, data, type, loop);
    const start = () => {
      try {
        playSamples(context, samples, loop, sound);
      } catch {
        // Samples Web Audio won't take: the element says if it can.
        this.#playElement(sound, data, type, loop);
      }
    };
    if (context.state === "running") return start();
    // Just made, or put to sleep by the system: it wakes in a moment. If it
    // may not (nobody has clicked yet), the element is tried, which says so.
    const late = new Promise((r) => setTimeout(r, 300));
    Promise.race([context.resume().catch(() => {}), late]).then(() => {
      if (finished) return;
      if (context.state === "running") start();
      else this.#playElement(sound, data, type, loop);
    });
  }

  /** The page's one AudioContext, for beeps and sounds; null without one. */
  #audioContext() {
    const Context = globalThis.AudioContext ?? globalThis.webkitAudioContext;
    try {
      if (Context) this.audio ??= new Context();
    } catch {
      // No sound device, or too many contexts.
    }
    return this.audio ?? null;
  }

  #playElement(sound, data, type, loop) {
    const mime = { wav: "audio/wav", aiff: "audio/aiff", mp3: "audio/mpeg", ogg: "audio/ogg", m4a: "audio/mp4", mid: "audio/midi" }[type] ?? "";
    const url = URL.createObjectURL(new Blob([data], mime ? { type: mime } : {}));
    const audio = new Audio(url);
    audio.loop = loop;
    const end = () => {
      URL.revokeObjectURL(url);
      sound.finish();
    };
    audio.addEventListener("ended", end);
    audio.addEventListener("error", end);
    sound.stop = () => {
      audio.pause();
      end();
    };
    audio.play().catch(end);
  }

  /** `play stop` (SND-2). */
  stopSound() {
    const playing = this.sound;
    if (!playing) return;
    this.sound = null;
    playing.stop?.();
    playing.finish();
  }

  /**
   * What `put` showed. The engine shows it in its Message Box palette
   * (MSG-3), so the page only keeps it, for tests and debugging.
   */
  message(text) {
    this.puts.push(text);
    if (this.puts.length > 1000) this.puts.shift();
  }

  answer(prompt, buttons, icon) {
    return this.#dialog(prompt, (form, done) => {
      buttons.forEach((label, i) => {
        const b = button(label, () => done(i));
        if (i === 0) b.classList.add("default");
        form.actions.append(b);
      });
      // Three or more stack in a column, the default on top (PCK-4).
      if (buttons.length >= 3) form.actions.classList.add("stacked");
      return 0; // Escape picks the first button, like Return in the terminal
    }, icon);
  }

  /**
   * `pick` (PCK-1): a list to choose lines from, one at a time or several
   * (Shift and Command or Control, as a list field does); the last button
   * is the default and gives the chosen lines; Escape presses the first.
   * Double-clicking a line chooses it with the last button.
   */
  pick(prompt, items, buttons, multiple) {
    return this.#dialog(prompt, (form, done) => {
      const list = document.createElement("select");
      list.className = "pick-list";
      list.multiple = multiple;
      list.size = Math.max(2, Math.min(items.length, 12));
      items.forEach((item, i) => list.append(new Option(item || "\u00a0", String(i + 1))));
      if (items.length) list.selectedIndex = 0;
      const chosen = () => [...list.selectedOptions].map((o) => Number(o.value));
      const last = buttons.length - 1;
      list.addEventListener("dblclick", () => done({ button: last, lines: chosen() }));
      form.body.append(list);
      buttons.forEach((label, i) => {
        const b = button(label, () => done({ button: i, lines: i === last ? chosen() : [] }));
        if (i === last) b.classList.add("default");
        form.actions.append(b);
      });
      // Three or more stack in a column, the default on top, as macOS's
      // alerts do (PCK-4).
      if (buttons.length >= 3) form.actions.classList.add("stacked", "default-last");
      form.onSubmit = () => done({ button: last, lines: chosen() });
      form.focus = list;
      return { button: 0, lines: [] };
    });
  }

  ask(prompt, initial, icon) {
    return this.#dialog(prompt, (form, done) => {
      const input = document.createElement("input");
      input.type = "text";
      input.value = initial ?? "";
      form.body.append(input);
      form.actions.append(button("Cancel", () => done(null)));
      const ok = button("OK", () => done(input.value));
      ok.classList.add("default");
      form.actions.append(ok);
      form.onSubmit = () => done(input.value);
      form.focus = input;
      return null;
    }, icon);
  }

  pickFile(prompt, types) {
    return this.#dialog(prompt || "Choose a file:", (form, done) => {
      // A browser opens its file picker only in answer to a click, so the
      // dialog offers a button for it.
      const input = document.createElement("input");
      input.type = "file";
      input.hidden = true;
      const accept = acceptFor(types);
      if (accept) input.accept = accept;
      input.addEventListener("change", async () => {
        const file = input.files?.[0];
        done(file ? { name: file.name, text: await file.text(), bytes: new Uint8Array(await file.arrayBuffer()) } : null);
      });
      form.body.append(input);
      form.actions.append(button("Cancel", () => done(null)));
      const choose = button("Choose file…", () => input.click());
      choose.classList.add("default");
      form.actions.append(choose);
      form.focus = choose;
      return null;
    });
  }

  color(prompt, initial) {
    return this.#dialog(prompt, (form, done) => {
      const input = document.createElement("input");
      input.type = "color";
      input.value = /^#[0-9a-f]{6}$/i.test(initial ?? "") ? initial : "#000000";
      form.body.append(input);
      form.actions.append(button("Cancel", () => done(null)));
      const ok = button("OK", () => done(input.value));
      ok.classList.add("default");
      form.actions.append(ok);
      return null;
    });
  }

  choose(prompt, options) {
    return this.#dialog(prompt, (form, done) => {
      const select = document.createElement("select");
      for (const option of options) select.append(new Option(option, option));
      form.body.append(select);
      form.actions.append(button("Cancel", () => done(null)));
      const ok = button("OK", () => done(select.value));
      ok.classList.add("default");
      form.actions.append(ok);
      form.focus = select;
      return null;
    });
  }

  notice(text) {
    return this.#dialog(text, (form, done) => {
      const ok = button("OK", () => done(undefined));
      ok.classList.add("default");
      form.actions.append(ok);
      return undefined;
    });
  }

  /**
   * Show a modal dialog with `prompt`, let `build` add its controls, and
   * settle with whatever the controls pass to `done`. `build` returns the
   * value for Escape (closing the dialog without a choice). `icon` is a
   * picture beside the prompt (DLG-5): a word and an address.
   */
  #dialog(prompt, build, icon) {
    const doc = this.home?.() ?? document;
    return new Promise((resolve) => {
      // Made in the window it shows in; the controls made with this page's
      // `document` move there when appended.
      const dialog = doc.createElement("dialog");
      const p = document.createElement("p");
      p.className = "prompt";
      p.textContent = prompt;
      const body = document.createElement("div");
      body.className = "body";
      const actions = document.createElement("div");
      actions.className = "actions";
      dialog.append(p, body, actions);
      if (icon?.src) {
        const picture = document.createElement("img");
        picture.src = icon.src;
        // Said by a screen reader before the prompt.
        picture.alt = icon.word;
        const head = document.createElement("div");
        head.className = "head";
        p.replaceWith(head);
        head.append(picture, p);
      }

      const form = { body, actions, onSubmit: null, focus: null };
      let settled = false;
      const done = (value) => {
        if (settled) return;
        settled = true;
        dialog.close();
        dialog.remove();
        this.onModal?.(null);
        resolve(value);
      };
      const onEscape = build(form, done);
      dialog.addEventListener("cancel", (e) => {
        e.preventDefault();
        done(onEscape);
      });
      dialog.addEventListener("keydown", (e) => {
        if (e.key === "Enter" && form.onSubmit && (e.target.tagName === "INPUT" || e.target.tagName === "SELECT")) {
          e.preventDefault();
          form.onSubmit();
        }
      });
      doc.body.append(dialog);
      dialog.showModal();
      this.onModal?.(doc.defaultView);
      (form.focus ?? actions.querySelector(".default"))?.focus();
    });
  }
}

function button(label, onClick) {
  const b = document.createElement("button");
  b.type = "button";
  b.textContent = label;
  b.addEventListener("click", onClick);
  return b;
}

/**
 * Classic Mac file types that HyperCard scripts pass to `answer file ...
 * of type`, and the extensions a browser knows them by. A HyperCard stack
 * (STAK) has no extension, so it filters nothing.
 */
const MAC_TYPES = {
  TEXT: [".txt"],
  PICT: [".pict", ".pct"],
  JPEG: [".jpg", ".jpeg"],
  GIFf: [".gif"],
  PNGf: [".png"],
  TIFF: [".tif", ".tiff"],
  "PDF ": [".pdf"],
  MooV: [".mov"],
  WAVE: [".wav"],
  AIFF: [".aif", ".aiff"],
  "MP3 ": [".mp3"],
  STAK: [],
};

/**
 * The file input's `accept` for `answer file ... of type`: a classic Mac
 * type becomes its extensions; anything else is an extension, so "txt",
 * ".txt" and "TXT" all become ".txt". Empty means any file.
 */
export function acceptFor(types) {
  const out = [];
  for (const raw of types ?? []) {
    if (raw in MAC_TYPES) {
      out.push(...MAC_TYPES[raw]);
      continue;
    }
    const t = raw.trim().toLowerCase();
    if (t) out.push(t.startsWith(".") ? t : `.${t}`);
  }
  return [...new Set(out)].join(",");
}

/**
 * A 16-bit WAV's samples for Web Audio (SND-12), `{ rate, channels }`, each
 * channel numbers from -1 to 1; null for any other file, or for one so long
 * (over 20 MB) that it is better played as it is read.
 */
export function wavSamples(bytes) {
  const b = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  if (b.length > 20e6) return null;
  const wav = readWav(b);
  if (!wav || wav.format.bits !== 16 || !wav.format.rate) return null;
  const { channels: count, rate } = wav.format;
  const frames = Math.floor(wav.samples.length / (2 * count));
  if (!frames) return null;
  const view = new DataView(wav.samples.buffer, wav.samples.byteOffset, wav.samples.byteLength);
  const channels = Array.from({ length: count }, (_, c) => {
    const out = new Float32Array(frames);
    for (let n = 0; n < frames; n++) out[n] = view.getInt16((n * count + c) * 2, true) / 32768;
    return out;
  });
  return { rate, channels };
}

function playSamples(context, { rate, channels }, loop, sound) {
  const buffer = context.createBuffer(channels.length, channels[0].length, rate);
  channels.forEach((samples, c) => buffer.copyToChannel(samples, c));
  const source = context.createBufferSource();
  source.buffer = buffer;
  source.loop = loop;
  source.connect(context.destination);
  source.addEventListener("ended", sound.finish);
  sound.stop = () => source.stop();
  source.start();
}

/** The sample rates every browser plays right (SND-8). */
const COMMON_RATES = new Set([8000, 11025, 16000, 22050, 32000, 44100, 48000]);

/** A plain-sample WAV's format and samples; null for any other file. */
function readWav(b) {
  const text = (at) => String.fromCharCode(...b.subarray(at, at + 4));
  if (b.length < 12 || text(0) !== "RIFF" || text(8) !== "WAVE") return null;
  const view = new DataView(b.buffer, b.byteOffset, b.byteLength);
  let format = null;
  let samples = null;
  for (let at = 12; at + 8 <= b.length; ) {
    const size = view.getUint32(at + 4, true);
    const body = at + 8;
    if (text(at) === "fmt " && size >= 16) {
      format = { tag: view.getUint16(body, true), channels: view.getUint16(body + 2, true), rate: view.getUint32(body + 4, true), bits: view.getUint16(body + 14, true) };
    } else if (text(at) === "data") {
      samples = b.subarray(body, Math.min(body + size, b.length));
    }
    // Chunks are padded to an even length.
    at = body + size + (size & 1);
  }
  if (!format || !samples || format.tag !== 1 || format.channels < 1) return null;
  return { format, samples };
}

/**
 * SND-8: a WAV file Safari plays at the right speed. Safari played the old
 * Mac rates (22,254.5 and 11,127 samples a second, kept as 22,255 and
 * 11,127) and 8-bit samples too fast (the maintainer's Monty Python stacks,
 * 2026-12-24); Chrome played them right. So a plain WAV whose samples
 * aren't 16-bit, or whose rate isn't a common one, is turned into 16-bit
 * samples at 44,100 a second, by straight-line steps between samples,
 * before it plays. Anything else, and a WAV this can't read, is given back
 * as it is. The stack keeps its own samples; only what plays changes.
 */
export function playableWav(bytes) {
  const b = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  const read = readWav(b);
  if (!read) return bytes;
  const { format, samples } = read;
  const { channels, rate, bits } = format;
  if (bits === 16 && COMMON_RATES.has(rate)) return bytes;
  if ((bits !== 8 && bits !== 16) || rate <= 0) return bytes;
  const width = bits / 8;
  const frames = Math.floor(samples.length / (width * channels));
  const sample = (frame, channel) => {
    const at = (frame * channels + channel) * width;
    return bits === 8 ? (samples[at] - 128) * 256 : (samples[at] | (samples[at + 1] << 8)) << 16 >> 16;
  };
  const out = 44100;
  const count = Math.floor((frames * out) / rate);
  const wav = new Uint8Array(44 + count * channels * 2);
  const w = new DataView(wav.buffer);
  const put = (at, s) => [...s].forEach((c, i) => (wav[at + i] = c.charCodeAt(0)));
  put(0, "RIFF");
  w.setUint32(4, 36 + count * channels * 2, true);
  put(8, "WAVEfmt ");
  w.setUint32(16, 16, true);
  w.setUint16(20, 1, true);
  w.setUint16(22, channels, true);
  w.setUint32(24, out, true);
  w.setUint32(28, out * channels * 2, true);
  w.setUint16(32, channels * 2, true);
  w.setUint16(34, 16, true);
  put(36, "data");
  w.setUint32(40, count * channels * 2, true);
  for (let n = 0; n < count; n++) {
    const pos = (n * rate) / out;
    const i = Math.floor(pos);
    const f = pos - i;
    for (let c = 0; c < channels; c++) {
      const a = sample(i, c);
      const next = i + 1 < frames ? sample(i + 1, c) : a;
      w.setInt16(44 + (n * channels + c) * 2, Math.round(a + (next - a) * f), true);
    }
  }
  return wav;
}
