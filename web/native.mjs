// native.mjs: the page's half of a native app (CLAUDE.md 5.18, STA-5,
// STA-6). `apps/xt-app/src/app.rs` is the program's half.
//
// Inside xt-app the page runs in the system's web view, which gives it
// `window.ipc.postMessage` to talk to the program around it. Through that,
// files are real files: `answer file` and its relatives show the system's
// dialogs, and scripts read and write the disk (STA-5). And the front
// stack's menubar becomes the system's (STA-6).
//
// Each request is JSON with an `id`; the program answers by calling
// `xtNative.reply(id, {ok, value | error})` in the page. A menu choice
// comes as `xtNative.menu(ref, line)`.

import { describeWindows, describeMenus } from "./backend.mjs";
import { mediaBlob } from "./library.mjs";


/** Where the page's own file store is in a native app (VFS-2). */
export const VFS_MOUNT = "/xtVFS";

/**
 * The address of the file an image shows or a player plays (MED-9), at once
 * or, for a file a native app reads, as a promise. `paths` are the full
 * paths a relative name may mean, one a line, the likeliest first (MED-10).
 */
export function linkedUrl(native, library, name, paths) {
  if (native?.has(name)) return native.mediaUrl(name);
  const stored = (path) => native?.inStore(path) ?? path;
  const plain = () => library.mediaUrl(stored(name));
  const inPage = (path) => {
    const url = library.mediaUrl(stored(path));
    return url === stored(path) ? null : url;
  };
  const list = paths ? String(paths).split("\n") : [];
  for (const [i, path] of list.entries()) {
    if (native?.has(path)) return native.firstMediaUrl(list.slice(i), inPage, plain);
    const url = inPage(path);
    if (url) return url;
  }
  return plain();
}

export class NativeApp {
  /**
   * The app this page runs in, or null in a browser. The program leaves a
   * key in the page, which every request must carry. It is taken away here,
   * so nothing else in the page can use it.
   */
  static find(page = globalThis) {
    const given = page.xtNativeApp;
    if (!given || typeof page.ipc?.postMessage !== "function") return null;
    delete page.xtNativeApp;
    return new NativeApp(given, page);
  }

  #key;
  #page;
  #next = 1;
  #waiting = new Map();
  #shown = "";
  #media = new Map();
  #found = new Map();

  constructor({ key, menus, alerts = false, windows = false, popups = false, clipboard = false, dragImages = false, shell = false, folders = {}, music = {}, environment = {} }, page) {
    this.#key = key;
    /** The system's folders by `specialFolderPath` name (VFS-3). */
    this.folders = folders && typeof folders === "object" ? folders : {};
    /** The sound bank and MIDI player the system has (SBK-7), as host info. */
    this.music = music && typeof music === "object" ? music : {};
    /** The app's environment variables, for `$NAME` (ENV-1). */
    this.environment = environment && typeof environment === "object" ? environment : {};
    this.#page = page;
    /** Where the system shows menus: "screen", "window", or "" (it doesn't). */
    this.menus = menus;
    /** Whether `answer` and `ask` are the system's alerts (STA-20). */
    this.alerts = alerts === true;
    /**
     * Whether the app makes the stacks' system windows itself, and sets
     * their kind, place, and size as the page says (STA-17, macOS); if not,
     * the page moves them itself.
     */
    this.windows = windows === true;
    /** Whether the system opens context menus and popups (MNU-32). */
    this.popups = popups === true;
    /** Whether the app reads and writes the system's clipboard (CPY-5). */
    this.clipboard = clipboard === true;
    /** Whether the app shows what is dragged in a window of its own (DRG-10). */
    this.dragImages = dragImages === true;
    // SHL-2: whether the app runs shell commands; it checks each one too.
    this.shellAllowed = shell === true;
    /** Called when the person moved or resized a stack's window, with the
     *  page's number for it and its content's "left,top,width,height". */
    this.onWindowMoved = () => {};
    /** Called when a stack's window came to the front. */
    this.onWindowFocused = () => {};
    /** Called when the person pressed a stack window's close box. */
    this.onWindowCloseAsked = () => {};
    /** Called when the person asks to quit (IDE-4): the program ends unless
     *  this holds the quit (`holdQuit`) at once; then it quits itself. */
    this.onQuitAsked = () => this.quit();
    /** Called with a menu's reference and a line when an item is chosen. */
    this.onMenu = () => {};
    /** Called when the real window moved, with its place (STA-9). */
    this.onPlace = () => {};
    /** Called with a MIDI message that came in for a callback (MID-6). */
    this.onMidi = () => {};
    /** Called with what happened on a socket, an event for the engine (SCK-8). */
    this.onSocket = () => {};
    page.xtNative = {
      reply: (id, answer) => this.#reply(id, answer),
      webProgress: (id, got, total) => this.#loads.get(id)?.(got, total),
      placed: (place) => this.onPlace(place),
      midi: (...news) => this.onMidi(...news),
      socket: (target, message, args) => this.onSocket({ target, message, args }),
      windowMoved: (seq, content) => this.onWindowMoved(seq, content),
      windowFocused: (seq) => this.onWindowFocused(seq),
      windowCloseAsked: (seq) => this.onWindowCloseAsked(seq),
      quitAsked: () => this.onQuitAsked(),
      menu: (ref, line) => {
        // The system may have changed the item's check mark by itself, so
        // the menus are sent again after the stack's script has run.
        this.#shown = "";
        this.onMenu(ref, line);
      },
    };
  }

  #send(message) {
    this.#page.ipc.postMessage(JSON.stringify({ key: this.#key, ...message }));
  }

  #ask(op, more) {
    return new Promise((resolve, reject) => {
      const id = this.#next++;
      this.#waiting.set(id, { resolve, reject });
      this.#send({ id, op, ...more });
    });
  }

  #reply(id, answer) {
    const waiting = this.#waiting.get(id);
    this.#waiting.delete(id);
    if (answer.ok) waiting?.resolve(answer.value);
    else waiting?.reject(new Error(answer.error));
  }

  /**
   * Is this a file on the disk? Full paths are; plain names stay in the
   * page's own store, as in a browser.
   */
  has(path) {
    return /^([/\\~]|[a-z]:[/\\])/i.test(path) && this.inStore(path) === null;
  }

  /**
   * VFS-2: the page's own file store is the folder /xtVFS here, beside the
   * real disk. A path in it, as the store knows it ("" for its top, else
   * from "/"), or null for a path on the disk.
   */
  inStore(path) {
    const p = String(path ?? "");
    if (p === VFS_MOUNT || p === VFS_MOUNT + "/") return "";
    return p.startsWith(VFS_MOUNT + "/") ? p.slice(VFS_MOUNT.length) : null;
  }

  /** VFS-1: is there a file (or folder) on the disk? */
  async exists(path, folder) {
    return (await this.#ask("exists", { path, folder })) === true;
  }

  /** VFS-1: `create folder` on the disk, with the folders above it. */
  createFolder(path) {
    return this.#ask("createFolder", { path });
  }

  /** VFS-1: `delete file` or `delete folder` (an empty one) on the disk. */
  deletePath(path, folder) {
    return this.#ask("deletePath", { path, folder });
  }

  /** SYS-2: `rename` on the disk. */
  renamePath(path, to) {
    return this.#ask("renamePath", { path, to });
  }

  /** SYS-3: a fact about the system, such as "machine", as text. */
  systemFact(what, folder) {
    return this.#ask("systemFact", { what, folder });
  }

  /** SHL-1: run a shell command in the app; the status, a line break, and
   *  what it wrote. It gets the environment variables scripts changed
   *  (ENV-2), as the engine writes them. */
  shell(command, shell = "shell", environment = "") {
    return this.#ask("shell", { command, shell, environment });
  }

  /** FGN-1: call a library in the app, such as the database's. */
  foreign(library, name, args) {
    return this.#ask("foreign", { library, name, args });
  }

  /** SCK-8: a socket command, as the engine wrote it; its answer's bytes. */
  async socket(call) {
    return Uint8Array.from(atob(await this.#ask("socket", { call })), (c) => c.charCodeAt(0));
  }

  /** Close every socket: the scripts that opened them are gone. */
  closeSockets() {
    this.#send({ op: "closeSockets" });
  }

  /** What wants to know how much has come of a load, by its request. */
  #loads = new Map();

  /** URL-17: a web address by the app's curl, in the background, until
   *  `signal` stops it. `progress` is told how much has come. */
  async webLoad(args, { signal, progress }) {
    const load = this.#next;
    const done = this.#ask("webLoad", { args });
    this.#loads.set(load, progress);
    signal?.addEventListener("abort", () => this.#send({ op: "webStop", load: String(load) }));
    try {
      return await done;
    } finally {
      this.#loads.delete(load);
    }
  }

  /** SHL-2: turn shell commands on (the app asks the person in the
   *  system's own dialog) or off; answers whether they are on. */
  async allowShell(on) {
    this.shellAllowed = (await this.#ask("allowShell", { on: on ? "true" : "false" })) === true;
    return this.shellAllowed;
  }

  /** Where the real window's content is, `x` and `y`, how far its `frame`
   *  reaches past it on each side, and the `screens`, each
   *  with its `rect` and `working` rect (STA-9). */
  window() {
    return this.#ask("window");
  }

  /**
   * The system's alert (STA-20): for `answer`, the number of the button
   * pressed, from 0; for `ask` (a `field` to start with), its text, or null
   * when cancelled.
   */
  alert({ prompt, buttons, field, icon }) {
    return this.#ask("alert", { prompt, buttons, ...(field === undefined ? {} : { field }), ...(icon ? { kind: icon.word } : {}) });
  }

  /**
   * Set one of the stacks' system windows (STA-17): `seq`, the page's
   * number for it; `asked`, where `window.open` put it; `kind`: normal,
   * palette, modal, or backdrop; `hides`, for a backdrop that hides while
   * another program is in front (BDR-2); its `title`; and its `content`'s
   * place and size, each rect "left,top,width,height".
   */
  stackWindow(window) {
    this.#send({ op: "stackWindow", ...window });
  }

  /** The next `window.open` is for a palette or a menu, which can have a
   *  palette's slim title bar (STA-30). */
  nextWindowIsPanel() {
    globalThis.ipc?.postMessage("panel");
  }

  /** The window of its own that follows the pointer in a drag (DRG-10):
   *  "show" a `png` of `width` by `height`, "follow" the pointer with a
   *  `cursor` (its CSS name), or "end". */
  dragImage(op, about = {}) {
    this.#send({ op: "dragImage", phase: op, ...about });
  }

  closeStackWindow(seq) {
    this.#send({ op: "closeStackWindow", seq });
  }

  /** Show or hide the engine's own window; with `closeHides`, its close
   *  box hides it instead of ending the program (IDE-3). */
  showEngineWindow(visible, closeHides = false) {
    this.#send({ op: "engineWindow", visible, closeHides });
  }

  /** The engine's own window covers the whole screen, or goes back (WIN-53). */
  engineFullscreen(on) {
    this.#send({ op: "engineFullscreen", on });
  }

  /** The system's print dialog, on a stack's window or, with no `seq`, on
   *  the engine's own (PRN-7). */
  print(seq) {
    return this.#ask("print", seq === undefined ? {} : { seq });
  }

  /** End the program. */
  quit() {
    this.#send({ op: "quit" });
  }

  /** Keep the program from ending while the page asks the person (IDE-4). */
  holdQuit() {
    this.#send({ op: "quitHeld" });
  }

  /** The system's file dialog: the paths chosen, one a line, or null. */
  dialog({ form, prompt, default: start, types }) {
    return this.#ask("dialog", { form, prompt, default: start, types });
  }

  async read(path) {
    return Uint8Array.from(atob(await this.#ask("read", { path })), (c) => c.charCodeAt(0));
  }

  /** A file to open as a stack: as read, but the app may unpack a StuffIt
   *  archive with the user's own unar first and give the stack inside
   *  (MAF-18). */
  async readStack(path) {
    return Uint8Array.from(atob(await this.#ask("readStack", { path })), (c) => c.charCodeAt(0));
  }

  write(path, bytes, append) {
    // `mediaUrl` made an address for the old contents.
    this.#media.delete(path);
    this.#found.clear();
    return this.#ask("write", { path, append, data: bytesToBase64(bytes) });
  }

  /** Save a stack, replacing the old file only when the new one is whole. */
  save(path, text) {
    return this.saveBytes(path, new TextEncoder().encode(text));
  }

  /** The same, for a stack in a binary format (OXT-20). */
  saveBytes(path, bytes) {
    return this.#ask("save", { path, data: bytesToBase64(bytes) });
  }

  list(path, folders, detailed) {
    return this.#ask("list", { path, folders, detailed });
  }

  /** An address a player can play a file from (PRT-11), or an image show
   *  it from (MED-9). */
  mediaUrl(path) {
    if (!this.#media.has(path)) {
      const url = this.read(path).then((bytes) => URL.createObjectURL(mediaBlob(path, bytes)));
      // A file that couldn't be read may be there the next time.
      url.catch(() => this.#media.delete(path));
      this.#media.set(path, url);
    }
    return this.#media.get(path);
  }

  /**
   * MED-10: the address of the first of these paths that can be read. Kept,
   * so that a card drawn again has it at once. `inPage` gives the address
   * of a path that is in the page's own store, and `otherwise` one for when
   * no path is there, which isn't kept: the file may be there the next time.
   */
  firstMediaUrl(paths, inPage, otherwise) {
    const key = paths.join("\n");
    if (!this.#found.has(key)) this.#found.set(key, this.#firstOf(key, paths, inPage, otherwise));
    return this.#found.get(key);
  }

  async #firstOf(key, paths, inPage, otherwise) {
    for (const path of paths) {
      const url = this.has(path) ? await this.mediaUrl(path).catch(() => null) : inPage(path);
      if (url) return url;
    }
    // Not before the caller above has put this promise in the map.
    await null;
    this.#found.delete(key);
    return otherwise();
  }

  /** What is on the system's clipboard (CPY-5), a line for each kind. */
  readClipboard() {
    return this.#ask("readClipboard", {});
  }

  /** Put these kinds on it: `[name, base64]` each. */
  writeClipboard(kinds) {
    return this.#ask("writeClipboard", { kinds: kinds.map(([name, data]) => ({ name, data })) });
  }

  /** Open a menu at a point of a window's content (MNU-32): the page's
   *  number for a stack's window, or undefined for the app's own. A choice
   *  comes as one from the menu bar does (`onMenu`). With `over`, the place
   *  of an item, counted from 1, that item is at the point (MNU-45). */
  popupMenu(seq, x, y, ref, items, over) {
    this.#send({ op: "popupMenu", seq, x, y, menus: [{ ref, title: "", enabled: true, items, over }] });
  }

  /** Show the menus for this view, if they changed. */
  showMenus(view, home, developing = false, typing = false) {
    if (!this.menus) return;
    const menus = systemMenus(view, home, developing, typing);
    const text = JSON.stringify(menus);
    if (text === this.#shown) return;
    this.#shown = text;
    this.#send({ op: "menubar", menus });
  }
}

/**
 * The menus the system shows (STA-6): the front window's, or else the
 * defaultMenubar (MNU-16), or else those of the app's own stack, `home`.
 * Behind a modal window those are there and can't be used. `developing`:
 * the development environment's menus (its defaultMenubar) stay, whatever
 * stack is in front, and a stack's own menus are drawn in its window, as
 * OpenXTalk's IDE does with `the editMenus` (STA-18).
 *
 * While objects are edited, and nobody is `typing` in a field, the Edit
 * menu is marked `objects`: its Copy, Paste, and so on are the menu's own,
 * since the system's act only on text (MNU-34).
 */
export function systemMenus(view, home, developing = false, typing = false) {
  const menus = menusShown(view, home, developing);
  const editing = Object.values(view?.windows ?? {}).some((w) => String(w.editing) === "true");
  return editing && !typing ? menus.map((m) => (m.title === "Edit" ? { ...m, objects: true } : m)) : menus;
}

function menusShown(view, home, developing) {
  const windows = describeWindows(view).filter((w) => !w.iconic);
  const front = windows.find((w) => w.top);
  const fallback = describeMenus(view?.menubar);
  if (front?.menubar.length && !(developing && fallback.length)) return front.menubar.map(asMenu);
  const own = (fallback.length ? fallback : (windows.find((w) => w.ref === home)?.menubar ?? [])).map(asMenu);
  return front?.mode === "modal" ? own.map((m) => ({ ...m, enabled: false })) : own;
}

const asMenu = ({ ref, label, enabled, items }) => ({ ref, title: label, enabled, items });

function bytesToBase64(bytes) {
  let text = "";
  // In pieces: a call can take only so many arguments.
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
}
