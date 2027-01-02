// host.mjs: the browser host. It answers the engine's requests (dialogs,
// saving and opening stacks) by asking a "ui" object, and keeps stack files
// in a StackLibrary.
//
// The ui object is the only part that touches the page, so tests can give
// a fake one. It has these methods, each returning a promise:
//
//   message(text)                       show text from `put`
//   answer(prompt, buttons) -> index    buttons to choose from
//   pick(prompt, items, buttons, multiple) -> { button, lines }   PCK-1
//   ask(prompt, default) -> text|null   a line of text
//   pickFile(prompt, types) -> {name, text}|null
//                                       a file from the person's computer
//                                       (the browser needs a click for this)
//   color(prompt, default) -> text|null a color, as #rrggbb
//   choose(prompt, options) -> text|null one of a list
//   notice(text)                        tell the person something
//
// Browser limits and what the host does about them (CLAUDE.md 5.18):
// - There are no paths. A picked file is known by its name, and `answer
//   file` returns that name, so `open stack it` works right after it.
// - `ask file` and `answer folder` just ask for a name: a page cannot see
//   the person's folders.
// - `save stack` keeps the stack in the browser's storage under its name;
//   the page offers it as a download from there.
// - Shell commands only in the native app, which runs them while the person
//   allows it (SHL-1, SHL-2); in a browser the engine refuses them.
//
// In a native app (STA-5) there are real files: `native` (native.mjs) shows
// the system's file dialogs, and full paths are on the disk.

import { databaseModuleBytes, databaseModuleText, databaseTextOf, PageDatabases } from "./database.mjs";
import { bankModuleText, BankMusic, PageMusic } from "./music.mjs";
import { PageMidi } from "./midi.mjs";
import { PageRecorder } from "./recording.mjs";
import { PageSpeech } from "./speech.mjs";
import { webLoad, webRequest } from "./fetch.mjs";
import { after } from "./timer.mjs";
import { acceptFor } from "./ui.mjs";

/** Bytes from base64 (a stack saved in a binary format, OXT-20). */
function base64Bytes(text) {
  return Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
}

/**
 * The visual effects `answer effect` offers: the engine's names, each with
 * its directions (VFX-1, crates/xt-core/src/effects.rs). The choice can be
 * used as it is: `visual effect it`, then `go next card`.
 */
export const EFFECTS = [
  "plain",
  "dissolve",
  ...["wipe", "scroll", "push"].flatMap((e) => ["left", "right", "up", "down"].map((d) => `${e} ${d}`)),
  ...["barn door", "iris", "zoom"].flatMap((e) => ["open", "close"].map((d) => `${e} ${d}`)),
  ...["left", "right", "up", "down"].map((d) => `reveal ${d}`),
  ...["top", "center", "bottom"].map((d) => `shrink to ${d}`),
  ...["top", "center", "bottom"].map((d) => `stretch from ${d}`),
  "venetian blinds",
  "checkerboard",
  ...["left", "right", "up", "down"].map((d) => `curl ${d}`),
  "flip left",
  "flip right",
];

export class BrowserHost {
  constructor(engine, ui, library) {
    this.engine = engine;
    this.ui = ui;
    this.library = library;
    /** Runs JavaScript in a browser part (PRT-11); the page sets it. */
    this.browserParts = null;
    /** The native app around the page (STA-5); the page sets it. */
    this.native = null;
    /** SQLite, once a script has opened a database (DB-6). */
    this.databases = null;
    this.databaseText = databaseModuleText;
    /** Gives the page's General MIDI player, or null (SBK-14). */
    this.startMusic = () => PageMusic.start();
    /** The same for music with a sound bank (SBK-2). */
    this.startBankMusic = async () => BankMusic.start(await databaseModuleBytes((await bankModuleText()).split("\n").pop()));
  }

  /**
   * REC-4: on a Mac the system asks the person; elsewhere an app just gets
   * the microphone, so the page asks, until someone says yes.
   */
  async #microphoneAllowed() {
    if (/^Mac/.test(globalThis.navigator?.platform ?? "")) return true;
    this.microphone ||= (await this.ui.answer("This stack wants to record sound with the microphone.", ["Don't Allow", "Allow"])) === 1;
    return this.microphone;
  }

  /** The loads going on (URL-17), by number: each can be stopped. */
  #loads = new Map();

  /** URL-17: load an address in the background, and tell the engine. */
  async #load({ id, args }) {
    const stop = new AbortController();
    this.#loads.set(id, stop);
    const tell = (news) => {
      if (stop.signal.aborted || this.engine.stopped) return;
      this.engine.webNews({ id, ...news });
      this.onNews?.();
    };
    const reply = await webLoad(args, {
      signal: stop.signal,
      progress: (got, total) => tell({ got, total }),
      native: this.native,
      library: this.library,
    });
    this.#loads.delete(id);
    tell({ reply });
  }

  /** MID-6: a message that came in is an event for the engine. */
  #midi() {
    const arrived = (event) => {
      if (this.engine.stopped) return;
      this.engine.hostEvent(event);
      this.onNews?.();
    };
    return new PageMidi({ native: this.native, arrived });
  }

  /** SCK-8: a socket command, which the app does; what happens on the
   *  sockets later is an event for the engine. */
  #socket(call) {
    this.usesSockets = true;
    this.native.onSocket = (event) => {
      if (this.engine.stopped) return;
      this.engine.hostEvent(event);
      this.onNews?.();
    };
    return this.native.socket(call);
  }

  /** Stop every load, and close the sockets: this engine is done. */
  stopLoads() {
    if (this.usesSockets) this.native.closeSockets();
    for (const stop of this.#loads.values()) stop.abort();
  }

  /** Run a script to the end. Rejects with the script's error. */
  run(source) {
    return this.engine.runScript(source, this.handlers());
  }

  /** Send an event from the page (a click) and run its handler to the end. */
  sendEvent(ref, message, args = []) {
    return this.engine.sendEvent(ref, message, this.handlers(), args);
  }

  /** A table's cell entered or left (TBL-9): see XtEngine.cellEvent. */
  cellEvent(ref, row, column, text) {
    return this.engine.cellEvent(ref, row, column, text, this.handlers());
  }

  /** A press in a list field (LFD-4): see XtEngine.listClick. */
  listClick(ref, line, extend, toggle) {
    return this.engine.listClick(ref, line, extend, toggle, this.handlers());
  }

  /** After an event: should the page do the default action? (EVT-1) */
  eventPassed() {
    return this.engine.eventPassed();
  }

  /** The person's selection in a field (SEL-2). */
  setFieldScroll(ref, x, y) {
    return this.engine.setFieldScroll(ref, x, y);
  }

  setSelection(ref, start, end, seq) {
    return this.engine.setSelection(ref, start, end, seq);
  }

  /** The pointer's place and button (EVT-2). */
  setPointer(x, y, down, click = false, extra = {}) {
    return this.engine.setPointer(x, y, down, click, extra);
  }

  /** The person edits a card with the mouse (EDM-4): see XtEngine.edit. */
  edit(op, ref, data) {
    return this.engine.edit(op, ref, data, this.handlers());
  }

  /** A path's handle dragged (GRC-6): see XtEngine.pathPreview. */
  pathPreview(ref, data) {
    return this.engine.pathPreview(ref, data);
  }

  /** A new control being drawn (TL-8): see XtEngine.createPreview. */
  createPreview(ref, data) {
    return this.engine.createPreview(ref, data);
  }

  /** Where a drag would put things (EDM-5): see XtEngine.editPreview. */
  editPreview(op, ref, data) {
    return this.engine.editPreview(op, ref, data);
  }

  /** Would anything hear a message (EVT-12): see XtEngine.heard. */
  heard(ref, message) {
    return this.engine.heard(ref, message);
  }

  /** What can complete the word being typed (IDE-9): see XtEngine.complete. */
  complete(ref, text, at, snippet) {
    return this.engine.complete(ref, text, at, snippet);
  }

  /** What each piece of a script is (IDE-8): see XtEngine.scriptWords. */
  scriptWords(script) {
    return this.engine.scriptWords(script);
  }

  /** A paint stroke so far (PNT-15): see XtEngine.paintPreview. */
  paintPreview(ref, points) {
    return this.engine.paintPreview(ref, points);
  }

  /** An image's SVG drawn as a PNG (DRW-4). */
  setPixels(ref, data) {
    return this.engine.setPixels(ref, data);
  }

  /** A picture no browser draws, as PNG bytes, or null (IMG-22). */
  picturePng(bytes) {
    return this.engine.picturePng(bytes);
  }

  /** A click in a field's text, before character `index` (EVT-5). */
  setFocus(ref) {
    return this.engine.setFocus(ref);
  }

  setClickChar(ref, index) {
    return this.engine.setClickChar(ref, index);
  }

  /** The keys held down (KEY-4): see XtEngine.setKeys. */
  setKeys(keys) {
    return this.engine.setKeys(keys);
  }

  /** Drag and drop (DRG-2): see XtEngine.drag. */
  drag(op, ref, data) {
    return this.engine.drag(op, ref, data);
  }

  /** Change a property from the page (typing into a field). */
  setProperty(ref, name, value) {
    return this.engine.setProperty(ref, name, value);
  }

  /** Stop the running script (INT-2); answers whether it stops. */
  interrupt() {
    return this.engine.interrupt();
  }

  /** Run the messages sent `in` some time that are due now (TMR-2). */
  tick() {
    return this.engine.tick(this.handlers());
  }

  /** Milliseconds until the next timed message, or null. */
  get idleMs() {
    return this.engine.idleMs;
  }

  /** What the page knows about the system, for the standard library. */
  setHostInfo(info) {
    return this.engine.setHostInfo(info);
  }

  /** The same, later, running any handler it sets off (THM-6). */
  updateHostInfo(info) {
    return this.engine.updateHostInfo(info, this.handlers());
  }

  /** The screen's size changed (the page's screen area). */
  setScreen(width, height) {
    return this.engine.setScreen(width, height);
  }

  /** Bring a stack's window to the front, as a click on it does. */
  focusWindow(ref) {
    return this.engine.windowAction({ action: "focus", ref }, this.handlers());
  }

  /** Move a stack's window, as dragging its title bar does. */
  moveWindow(ref, rect) {
    return this.engine.windowAction({ action: "move", ref, rect }, this.handlers());
  }

  /** Choose a menu item, as clicking it does. */
  chooseMenuItem(ref, item) {
    return this.engine.chooseMenuItem(ref, item, this.handlers());
  }

  /** Resize a stack's window, as dragging its resize grip does. */
  resizeWindow(ref, rect) {
    return this.engine.windowAction({ action: "resize", ref, rect }, this.handlers());
  }

  /**
   * QIT-3 (maintainer, 2026-12-26): `quit` in a web page. The nearest it can
   * come to ending is to start again, so it asks whether to reload. Not
   * waited for: the script has ended. Where stacks have unsaved changes, the
   * browser asks about them itself as the page reloads (IDE-4).
   */
  #quitInPage(code) {
    this.ui.log?.(`A script quit${code ? ` (exit code ${code})` : ""}: its scripts stopped.`);
    if (this.asksReload) return;
    this.asksReload = true;
    Promise.resolve(this.ui.answer("The stack has quit. Reload the page to start again?", ["Not Now", "Reload"]))
      .then((button) => button === 1 && this.ui.reload?.())
      .finally(() => (this.asksReload = false));
  }

  /** A stack stops covering the screen, as after Escape (WIN-52). */
  leaveFullscreen(ref) {
    return this.engine.windowAction({ action: "leaveFullscreen", ref }, this.handlers());
  }

  /** Minimize a stack's window to the taskbar, or bring it back. */
  minimizeWindow(ref) {
    return this.engine.windowAction({ action: "minimize", ref }, this.handlers());
  }

  restoreWindow(ref) {
    return this.engine.windowAction({ action: "restore", ref }, this.handlers());
  }

  /** Close a stack's window, as its close button does. */
  closeWindow(ref) {
    return this.engine.windowAction({ action: "close", ref }, this.handlers());
  }

  /** What to show: the current card and its parts (backend.mjs draws it). */
  view() {
    const view = this.engine.view();
    // IMG-23: large pictures as Blob URLs, on a page that draws.
    if (this.pictureUrls) this.pictureUrls.fill(view);
    // FNT-9
    return this.loadedFonts ? this.loadedFonts.fill(view) : view;
  }

  /** The handlers XtEngine.runScript calls for each kind of request. */
  handlers() {
    const ui = this.ui;
    const library = this.library;
    const onDisk = (path) => this.native?.has(path);
    // VFS-2: a path in the page's own store, as the store knows it; in a
    // native app the store is /xtVFS.
    const store = (path) => this.native?.inStore(path) ?? path;
    return {
      message: (text) => ui.message(text),
      // Warnings (WRN-1) go to the page's Console when it has one, else
      // to the browser's console.
      warn: ui.warn ? (w) => ui.warn(w) : undefined,
      beep: (times) => ui.beep(times),
      flushEvents: (kind) => this.onFlush?.(kind),
      // `popup button` (MNU-30): the screen opens it, over what it draws.
      openMenu: (menu) => this.onMenu?.(menu),
      // `quit` (QIT-1): every script has stopped. A native app ends, as its
      // Quit does, so the IDE asks about unsaved stacks first (QIT-2); a
      // web page can't close itself, so it asks whether to start again.
      quit: (code) => (this.native ? this.native.onQuitAsked() : this.#quitInPage(code)),
      // `put x into the clipboard` (CPY-5): onto the system's clipboard
      // too, by the app, or where the browser allows it (it may need a click
      // first); the engine keeps its own copy either way.
      writeClipboard: (kinds) => {
        const write = this.native?.clipboard ? this.native.writeClipboard(kinds) : webClipboardWrite(kinds);
        this.clipboardWritten = write.then(() => true, () => false);
      },
      // The kinds on the system's clipboard. A browser gives text, HTML, and
      // PNG pictures, and may ask the person first.
      clipboard: async () => {
        // What the browser didn't take is still the engine's: an older copy
        // on the system's clipboard must not replace it.
        if ((await this.clipboardWritten) === false) throw new Error("the browser didn't take what was copied");
        return this.native?.clipboard ? this.native.readClipboard() : webClipboardRead();
      },
      // `play` (SND-2): one sound at a time; `done` tells the engine it
      // ended, for `the sound`.
      play: (sound, done) => {
        this.#stopMidi();
        return ui.play ? ui.play(sound, done) : done();
      },
      load: (load) => this.#load(load),
      stopLoad: (id) => this.#loads.get(id)?.abort(),
      stopSound: () => {
        ui.stopSound?.();
        this.#stopMidi();
      },
      // A script that waits (`wait`, the steps of `move`) shows what it
      // has done so far first, as HyperCard and LiveCode do: so a card
      // change and its visual effect are seen at once, not when the whole
      // handler ends.
      sleep: (ms) => {
        this.onSleep?.();
        return new Promise((r) => after(ms, r));
      },
      pause: () => this.onPause?.(),
      // In a native app on macOS, the system's alerts (STA-20); if it
      // can't show one, the page's dialog.
      answer: (req) =>
        this.#alert({ prompt: req.prompt, buttons: req.buttons, icon: req.icon }, () => ui.answer(req.prompt, req.buttons, req.icon)),
      pick: (req) => ui.pick(req.prompt, req.items, req.buttons, req.multiple),
      ask: (req) => this.#alert({ prompt: req.prompt, field: req.default ?? "", icon: req.icon }, () => ui.ask(req.prompt, req.default, req.icon)),
      dialog: (req) => this.#dialog(req),
      // OXT-20: OpenXTalk's format comes as base64 bytes in data.
      save: async (req) => {
        if (req.data !== undefined) {
          const bytes = base64Bytes(req.data);
          return onDisk(req.path) ? this.native.saveBytes(req.path, bytes) : library.saveBytes(store(req.path), bytes);
        }
        return onDisk(req.path) ? this.native.save(req.path, req.text) : library.save(store(req.path), req.text);
      },
      open: async (req) => (onDisk(req.path) ? this.native.readStack(req.path) : library.openBytes(store(req.path))),
      // `do ... as javascript` (JS-1): run in this page, globally, as an
      // indirect eval does; the value of the last expression comes back,
      // a promise awaited first. The engine has checked the user level.
      // With `in`, inside a browser part's own page (PRT-11).
      javascript: async (req) => {
        if (req.in) {
          if (!this.browserParts) throw new Error("This page doesn't show browser parts");
          return this.browserParts(req.in, req.code);
        }
        return await (0, eval)(req.code);
      },
      // FGN-1: a library outside the engine.
      foreign: async (req) => {
        // TTS-1: the browser speaks, or the app where its web view can't.
        if (req.library === "speech") {
          this.speech ??= PageSpeech.find(globalThis);
          if (this.speech) return this.speech.call(req.name, req.args);
          if (!this.native) return PageSpeech.none(req.name);
        }
        // REC-4, REC-6: the browser records, and asks for the microphone.
        if (req.library === "recording") {
          if (!this.native) return (this.recorder ??= new PageRecorder()).call(req.name, req.args);
          if (req.name === "startRecording" && !(await this.#microphoneAllowed())) return `t${btoa("The microphone isn't allowed")}`;
        }
        // MID-3: the browser's ports, or the app's.
        if (req.library === "midiPorts") return (this.midi ??= this.#midi()).call(req.name, req.args);
        // SBK-1, SBK-14: the app's system plays MIDI, or the page does.
        if (req.library === "music") return this.#music(req);
        // URL-12: the app's curl, or the browser's fetch.
        if (!this.native && req.library === "web") return webRequest(req.args);
        if (!this.native && req.library === "database") return this.#database(req.name, req.args);
        if (!this.native) throw new Error(`${req.name}: a web page has no ${req.library} library; the libreXTalk app and xt do`);
        return this.native.foreign(req.library, req.name, req.args);
      },
      // SCK-8: only the app has sockets.
      ...(this.native ? { socket: (req) => this.#socket(req.call) } : {}),
      // SHL-1: a shell command, run by the native app, which checks it
      // is allowed: its status, a line break, and its output.
      shell: async (req) => {
        if (!this.native) throw new Error("Shell commands need the libreXTalk app");
        return this.native.shell(req.command, req.shell, req.environment);
      },
      // The room a control's text needs (MSR-1); the screen measures it.
      measure: async (req) => {
        // FNT-9: in a font this very handler may have loaded.
        this.loadedFonts?.use(this.engine.fonts());
        await this.loadedFonts?.loaded();
        return this.measure?.(req.part) ?? null;
      },
      // An object as a PNG file (SNP-1); the screen draws it.
      snapshot: async (req) => {
        if (!this.snapshot) throw new Error("nothing is drawn here");
        return this.snapshot(req.what);
      },
      // Pages of cards to print (PRN-4); the screen draws them.
      print: async (req) => {
        if (!this.print) throw new Error("nothing is drawn here");
        return this.print(req.job);
      },
      // Files by url (URL-1, URL-2): the engine has checked permission.
      // `the files` and `the folders` (FLD-2, VFS-1): what is directly in
      // a folder of the page's store.
      listFolder: async (req) => {
        const folders = req.folders === true || req.folders === "true";
        const detailed = req.detailed === true || req.detailed === "true";
        if (onDisk(req.path)) return this.native.list(req.path, folders, detailed);
        const path = store(req.path);
        if (!library.exists(path, true)) throw new Error("can't open directory");
        if (folders) return library.folderNames(path);
        return detailed ? library.fileDetails(path) : library.fileNames(path);
      },
      // VFS-1: the page's files and folders, or the disk's in the app.
      exists: async (req) => {
        const folder = req.folder === true || req.folder === "true";
        if (onDisk(req.path)) return this.native.exists(req.path, folder);
        return library.exists(store(req.path), folder);
      },
      createFolder: async (req) => (onDisk(req.path) ? this.native.createFolder(req.path) : library.makeFolder(store(req.path))),
      deletePath: async (req) => {
        const folder = req.folder === true || req.folder === "true";
        return onDisk(req.path) ? this.native.deletePath(req.path, folder) : library.deletePath(store(req.path), folder);
      },
      // SYS-2: both on the disk or both in the page's store: as in
      // OpenXTalk, a rename doesn't move between disks.
      renamePath: async (req) => {
        if (Boolean(onDisk(req.path)) !== Boolean(onDisk(req.to))) {
          throw new Error(`Can't rename "${req.path}" to "${req.to}": one is on the disk and one in the page's own files`);
        }
        return onDisk(req.path) ? this.native.renamePath(req.path, req.to) : library.renamePath(store(req.path), store(req.to));
      },
      // SYS-3: the native app asks the system. A browser tells a page
      // nothing of the computer's name, disks, model, or processes, and a
      // page has no command line, so in one these are empty; only a name
      // for a temporary file, in the page's store, is ours to give.
      systemFact: async (req) => {
        if (this.native) {
          // The page's own store is no disk, so it has no free space.
          if (req.what === "diskSpace" && !onDisk(req.folder)) return "";
          return this.native.systemFact(req.what, req.folder);
        }
        return req.what === "tempName" ? library.tempName() : "";
      },
      readUrl: async (req) => {
        if (/^https?:/i.test(req.url)) return fetchBytes(req.url);
        const url = urlPath(req.url);
        if (onDisk(url)) return this.native.read(url);
        const path = store(url);
        // DB-6: a database as it is now.
        this.databases?.keep();
        // The IDE's SVG icon families (SVI-3) are files beside the page,
        // fetched when a family is loaded, as the IDE's stacks are.
        const beside = path.replace(/^\//, "");
        if (beside.startsWith("icons/") && !beside.includes("..")) {
          try {
            return library.readFile(path);
          } catch {
            return fetchBytes(beside);
          }
        }
        return library.readFile(path);
      },
      writeUrl: async (req) => {
        const path = urlPath(req.url);
        const append = req.append === true || req.append === "true";
        return onDisk(path) ? this.native.write(path, req.data, append) : library.writeFile(store(path), req.data, req.append);
      },
    };
  }

  /** End the MIDI music, if any. The next call waits for the app's end. */
  #stopMidi() {
    if (!this.midi) return;
    clearTimeout(this.midi.timer);
    this.midi = null;
    this.pageMusic?.stop();
    this.bankMusic?.stop();
    this.midiStopped = this.native?.foreign("music", "xtStopMIDI", "").catch(() => {});
  }

  /**
   * A call for music: the app's own player answers, else the page's
   * (SBK-14). An empty answer is that neither can, and the engine's own
   * voices play the notes.
   */
  async #music({ name, args }) {
    await this.midiStopped;
    const nothing = "t";
    if (!name.startsWith("xtPlayMIDI")) {
      if (this.native) return this.native.foreign("music", name, args);
      return name === "soundBanks" ? `t${btoa("internal")}` : nothing;
    }
    const playing = { timer: 0 };
    this.midi = playing;
    // `the sound` is done when the music ends.
    const done = (seconds) => {
      playing.timer = setTimeout(() => this.engine.soundDone("MIDI"), seconds * 1000);
    };
    const [data, bank, loops] = args.split(",").map((one) => one.slice(1));
    const looping = atob(loops ?? "") === "true";
    try {
      let answer = this.native ? await this.native.foreign("music", name, args) : nothing;
      if (answer === nothing) answer = await this.#pageMusic(playing, data, looping, name === "xtPlayMIDIWith" && bank ? `t${bank}` : "");
      const seconds = Number(atob(answer.slice(1)));
      if (!looping && answer.startsWith("t") && seconds > 0) done(seconds);
      if (answer.startsWith("e")) done(0);
      return answer;
    } catch (e) {
      done(0);
      throw e;
    }
  }

  /** Play with a bank in the page's files, or with the page's instruments:
   *  the length, or empty with neither. */
  async #pageMusic(playing, data, looping, bank) {
    const bytes = Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
    // In an app, a bank is a file of the computer's, which the app plays.
    if (bank && !this.native) {
      const path = databaseTextOf(bank);
      if (!this.library.exists(path)) throw new Error(`There is no sound bank at "${path}"`);
      try {
        this.bankMusic ??= await this.startBankMusic();
      } catch (e) {
        // The page's own instruments are better than none.
        this.ui.log?.(e?.message ?? String(e), "error");
      }
      if (this.bankMusic) {
        if (this.midi !== playing) return `t${btoa("0")}`;
        try {
          return `t${btoa(String(this.bankMusic.play(bytes, looping, this.library.readFile(path))))}`;
        } catch (e) {
          // A module that failed outright is no use any more.
          if (e instanceof WebAssembly.RuntimeError) {
            this.bankMusic = null;
            throw new Error(`The sound bank "${path}" is damaged`);
          }
          throw new Error(`Can't use the sound bank "${path}": ${e.message}`);
        }
      }
    }
    this.pageMusic ??= await this.startMusic();
    if (!this.pageMusic) return "t";
    // Another sound, or a stop, came while it loaded.
    if (this.midi !== playing) return `t${btoa("0")}`;
    return `t${btoa(String(this.pageMusic.play(bytes, looping)))}`;
  }

  /** DB-6: SQLite in the page, loaded when a script opens a database. */
  async #database(name, args) {
    if (!this.databases) {
      if (name !== "openDatabase") return PageDatabases.none(name);
      try {
        const bytes = await databaseModuleBytes(await this.databaseText());
        this.databases = await PageDatabases.start(bytes, this.library, (why) => this.ui.log?.(why, "error"));
      } catch (e) {
        return PageDatabases.problem(e?.message ?? e);
      }
      // The last changes, when the page is closed or reloaded.
      globalThis.addEventListener?.("pagehide", () => this.databases.keep());
    }
    return this.databases.call(name, args);
  }

  /** The system's alert if the app has them (STA-20), else `page()`. */
  async #alert(alert, page) {
    if (!this.native?.alerts) return page();
    try {
      return await this.native.alert(alert);
    } catch {
      return page();
    }
  }

  async #dialog(req) {
    const ui = this.ui;
    if (this.native && /^(answer (files?|folder|program)|ask file)$/.test(req.form)) {
      // The system's dialogs want extensions without their dots.
      const types = acceptFor(req.types).split(",").filter(Boolean).map((t) => t.slice(1));
      return this.native.dialog({ ...req, types });
    }
    switch (req.form) {
      // `answer files` (DLG-9): one file for now; it is a list of one.
      case "answer files":
      case "answer file": {
        const file = await ui.pickFile(req.prompt, req.types);
        return file ? this.library.addPicked(file.name, file.text, file.bytes) : null;
      }
      case "ask file":
        return ui.ask(req.prompt || "Save as:", req.default);
      case "answer folder":
        return ui.ask(req.prompt || "Folder:", req.default);
      // DLG-10: a page can't see the computer's programs; a native app
      // shows the system's picker, above.
      case "answer program":
        await ui.notice("This page can't choose a program; the libreXTalk app can.");
        return null;
      case "answer color":
        return ui.color(req.prompt || "Choose a color:", req.default);
      case "answer effect":
        return ui.choose("Choose a visual effect:", EFFECTS);
      default:
        await ui.notice(`This page can't show "${req.form}" yet.`);
        return null;
    }
  }
}

/** The path in a `file:` or `binfile:` url. */
function urlPath(url) {
  const at = url.indexOf(":");
  return url.slice(at + 1).replace(/^\/\//, "");
}

/**
 * A web address's bytes (URL-1). The browser's own rules apply: a page can
 * read another site only if that site allows it (CORS).
 */
async function fetchBytes(url) {
  let response;
  try {
    response = await fetch(url);
  } catch {
    throw new Error(`Can't read "${url}": the site isn't reachable, or doesn't let pages read it (CORS)`);
  }
  if (!response.ok) throw new Error(`Can't read "${url}": ${response.status} ${response.statusText}`);
  return new Uint8Array(await response.arrayBuffer());
}

/** The kinds a browser's clipboard takes (CPY-5). */
const WEB_KINDS = { text: "text/plain", html: "text/html", png: "image/png", svg: "image/svg+xml" };

async function webClipboardWrite(kinds) {
  if (!kinds.length) return navigator.clipboard.writeText("");
  const data = {};
  for (const [kind, coded] of kinds) {
    const type = WEB_KINDS[kind] ?? Object.values(WEB_KINDS).find((t) => t === kind);
    // Not every browser takes SVG as a kind of its own.
    if (type === "image/svg+xml" && !globalThis.ClipboardItem?.supports?.(type)) continue;
    if (type) data[type] = new Blob([Uint8Array.from(atob(coded), (c) => c.charCodeAt(0))], { type });
  }
  // Only for the engine, such as copied objects.
  if (!Object.keys(data).length) throw new Error("A browser can't hold this on its clipboard");
  if (typeof ClipboardItem === "undefined") return navigator.clipboard.writeText(await data["text/plain"].text());
  await navigator.clipboard.write([new ClipboardItem(data)]);
}

async function webClipboardRead() {
  const lines = [];
  for (const item of await navigator.clipboard.read()) {
    for (const type of item.types) {
      const bytes = new Uint8Array(await (await item.getType(type)).arrayBuffer());
      let text = "";
      for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
      lines.push(`${type}\t${btoa(text)}`);
    }
  }
  return lines.join("\n");
}
