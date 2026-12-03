// native.mjs: the page's half of the bridge to xt-app, the native wrapper
// (CLAUDE.md 5.18, STA-4, STA-5).
//
// Inside xt-app the page runs in the system's web view, which gives it
// `window.ipc.postMessage` to talk to the program around it. Through that,
// files are real files: `answer file`, `ask file`, and `answer folder` show
// the system's dialogs and give real paths, and `url "file:..."`, `save
// stack`, and `open stack` read and write the disk (STA-4). And the front
// stack's menubar becomes the system's menu bar (STA-5).
//
// Each request is JSON with an `id`; the program answers by calling
// `xtNative.reply(id, {ok, value | error})` in the page. A menu choice
// comes back as `xtNative.menu(ref, line)`.

export class NativeBridge {
  /** Is this page inside xt-app? */
  static available() {
    return typeof window !== "undefined" && typeof window.ipc?.postMessage === "function";
  }

  constructor() {
    this.next = 1;
    this.pending = new Map();
    /** Called with (menu button reference, line) when an item is chosen. */
    this.onMenu = null;
    this.menubar = "";
    globalThis.xtNative = this;
  }

  #send(message) {
    window.ipc.postMessage(JSON.stringify(message));
  }

  #call(op, args) {
    return new Promise((resolve, reject) => {
      const id = this.next++;
      this.pending.set(id, { resolve, reject });
      this.#send({ id, op, ...args });
    });
  }

  /** The program's answer to a request. */
  reply(id, result) {
    const waiting = this.pending.get(id);
    if (!waiting) return;
    this.pending.delete(id);
    if (result?.ok) waiting.resolve(result.value ?? null);
    else waiting.reject(new Error(result?.error ?? "The app couldn't do that"));
  }

  /** A menu item the person chose in the system's menu bar. */
  menu(ref, line) {
    this.onMenu?.(ref, line);
  }

  /** Tell the window the stack's title and size. */
  fit(title, width, height) {
    this.#send({ op: "fit", title, width, height });
  }

  /**
   * `answer file`, `ask file`, `answer folder`: the system's dialog. The
   * path chosen, or null if cancelled.
   */
  dialog(req) {
    return this.#call("dialog", {
      form: req.form,
      prompt: req.prompt ?? "",
      default: req.default ?? "",
      types: (req.types ?? []).map(String),
    });
  }

  /** A file's bytes. */
  async read(path) {
    return nativeFromBase64(await this.#call("read", { path }));
  }

  /** Write (or, with `append`, add to) a file. */
  write(path, bytes, append = false) {
    return this.#call("write", { path, data: nativeToBase64(bytes), append });
  }

  /**
   * The front window's menubar as system menus (STA-5): sent only when it
   * changed. Each menu is its button's reference, its title, and its items
   * as the view gives them (label, depth for submenus, enabled, check,
   * separator, shortcut, line).
   */
  showMenubar(view) {
    const front = Object.values(view.windows ?? {}).find((w) => w.top === true || w.top === "true");
    const menus = (front?.menubar ?? []).map((b) => ({
      ref: b.ref,
      title: String(b.props?.label || b.props?.name || ""),
      enabled: b.props?.enabled !== false && b.props?.enabled !== "false",
      items: (b.menu ?? []).map((i) => ({
        label: String(i.label ?? ""),
        depth: Number(i.depth) || 0,
        enabled: i.enabled === true || i.enabled === "true",
        checked: i.checked === true || i.checked === "true" ? true : i.checked === "" ? null : false,
        separator: i.separator === true || i.separator === "true",
        shortcut: String(i.shortcut ?? ""),
        line: Number(i.line) || 0,
      })),
    }));
    const json = JSON.stringify(menus);
    if (json === this.menubar) return;
    this.menubar = json;
    this.#send({ op: "menubar", menus });
  }
}

function nativeToBase64(bytes) {
  let s = "";
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(s);
}

function nativeFromBase64(text) {
  return Uint8Array.from(atob(text ?? ""), (c) => c.charCodeAt(0));
}
