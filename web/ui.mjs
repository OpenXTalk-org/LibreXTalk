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
      const Context = globalThis.AudioContext ?? globalThis.webkitAudioContext;
      if (!Context) return;
      this.audio ??= new Context();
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
   * `play` (SND-2): the sound file's bytes in an `<audio>` element, which
   * plays WAV, MP3, AAC, and Ogg (AIFF in Safari). Like the beep, it is
   * silent until the person has used the page. `done` is called when it
   * ends, is stopped, or can't play.
   */
  play({ data, type, looping }, done) {
    this.stopSound();
    const mime = { wav: "audio/wav", aiff: "audio/aiff", mp3: "audio/mpeg", ogg: "audio/ogg", m4a: "audio/mp4", mid: "audio/midi" }[type] ?? "";
    const url = URL.createObjectURL(new Blob([data], mime ? { type: mime } : {}));
    const audio = new Audio(url);
    audio.loop = Boolean(looping === true || looping === "true");
    let finished = false;
    const finish = () => {
      if (finished) return;
      finished = true;
      URL.revokeObjectURL(url);
      if (this.sound?.audio === audio) this.sound = null;
      done();
    };
    audio.addEventListener("ended", finish);
    audio.addEventListener("error", finish);
    this.sound = { audio, finish };
    audio.play().catch(finish);
  }

  /** `play stop` (SND-2). */
  stopSound() {
    const playing = this.sound;
    if (!playing) return;
    this.sound = null;
    playing.audio.pause();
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

  answer(prompt, buttons) {
    return this.#dialog(prompt, (form, done) => {
      buttons.forEach((label, i) => {
        const b = button(label, () => done(i));
        if (i === 0) b.classList.add("default");
        form.actions.append(b);
      });
      // Three or more stack in a column, the default on top (PCK-4).
      if (buttons.length >= 3) form.actions.classList.add("stacked");
      return 0; // Escape picks the first button, like Return in the terminal
    });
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

  ask(prompt, initial) {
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
    });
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
   * value for Escape (closing the dialog without a choice).
   */
  #dialog(prompt, build) {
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
