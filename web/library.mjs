// library.mjs: where the browser host keeps stack files.
//
// A web page has no folders it can read, so "files" here are named texts
// from three places, looked up in this order:
//
// 1. Files the person picked with `answer file` or the page's Open button.
//    The browser gives the page their contents, not a path, so they are
//    known by file name.
// 2. Stacks saved with `save stack`, kept in the browser's own storage
//    (localStorage) so they are still there after a reload.
// 3. Nothing else: an unknown name is an error the script can catch.
//
// It has no DOM code, so Node.js tests can use it with a fake storage.

const PREFIX = "librextalk:stack:";
// Files written in the IDE's folders (IDE-2), kept in the browser's storage
// as base64, so they are there on the next visit.
const KEPT = "librextalk:file:";
/** The folders `specialFolderPath` names in a page (IDE-2): what a script
 *  writes under them outlives the page. */
export const KEPT_FOLDERS = { preferences: "/preferences", support: "/support" };

/** Whether a file is in one of the kept folders. */
function kept(path) {
  return Object.values(KEPT_FOLDERS).some((folder) => path.startsWith(folder + "/"));
}

/** A kept folder's path with its last slash, or null for another folder. */
function keptFolder(folder) {
  const path = `${String(folder ?? "").replace(/\/+$/, "")}/`;
  return kept(path) || Object.values(KEPT_FOLDERS).includes(path.slice(0, -1)) ? path : null;
}

function keptText(bytes) {
  let text = "";
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
}

function keptBytes(text) {
  return Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
}

export class StackLibrary {
  /**
   * `storage` is anything with getItem, setItem, removeItem, key, and
   * length, like window.localStorage. Without one, saved stacks last only
   * as long as the page.
   */
  constructor(storage = null) {
    this.storage = storage;
    this.picked = new Map(); // file name -> text
    this.pickedBytes = new Map(); // file name -> bytes, for binfile:
    this.written = new Map(); // files scripts wrote: name -> bytes
    this.memory = new Map(); // used when there is no storage
    this.times = new Map(); // name -> seconds it was picked or written (FLD-3)
    // What earlier visits wrote in the kept folders (IDE-2).
    try {
      for (let i = 0; i < (storage?.length ?? 0); i++) {
        const key = storage.key(i);
        if (key?.startsWith(KEPT)) this.written.set(key.slice(KEPT.length), keptBytes(storage.getItem(key)));
      }
    } catch {
      // Storage is off or unreadable: start without them.
    }
  }

  /** A file the person picked; returns the name scripts can use for it. */
  addPicked(name, text, bytes = null) {
    this.picked.set(name, text);
    if (bytes) this.pickedBytes.set(name, bytes);
    this.times.set(name, Math.floor(Date.now() / 1000));
    return name;
  }

  /**
   * What a url names, as bytes (URL-1): a file a script wrote, a file the
   * person picked, or a saved stack. A page has no file system, so these
   * are all it can read.
   */
  readFile(path) {
    if (this.written.has(path)) return this.written.get(path);
    if (this.pickedBytes.has(path)) return this.pickedBytes.get(path);
    const text = this.picked.has(path) ? this.picked.get(path) : this.#stored(path);
    if (text !== null && text !== undefined) return new TextEncoder().encode(text);
    throw new Error(`No file named "${path}" (choose it with answer file first)`);
  }

  /**
   * An address a video or audio element can play (PRT-11): a web or data
   * address as it is, a picked or written file as a blob address.
   */
  mediaUrl(name) {
    if (/^(https?|data|blob):/i.test(name)) return name;
    const bytes = this.written.get(name) ?? this.pickedBytes.get(name);
    if (!bytes) return name;
    this.blobs ??= new Map();
    if (!this.blobs.has(name)) this.blobs.set(name, URL.createObjectURL(new Blob([bytes])));
    return this.blobs.get(name);
  }

  /**
   * A script writes a file (URL-2), with `put ... into url` or `close file`
   * (STR-1): kept in this page, in memory, so a page's scripts can open,
   * read, and write files as on a disk. Files in the IDE's folders,
   * /preferences and /support, are kept in the browser's storage too, so
   * they outlive the page (IDE-2); other files last as long as the page.
   */
  writeFile(path, bytes, append) {
    const before = append && this.written.has(path) ? this.written.get(path) : new Uint8Array(0);
    const all = new Uint8Array(before.length + bytes.length);
    all.set(before);
    all.set(bytes, before.length);
    this.written.set(path, all);
    this.times.set(path, Math.floor(Date.now() / 1000));
    if (kept(path) && this.storage) {
      try {
        this.storage.setItem(KEPT + path, keptText(all));
      } catch (e) {
        // Full, or switched off (a private window): it lasts as long as the page.
        throw new Error(`The browser would not keep "${path}": ${e?.message ?? e}`);
      }
    }
  }

  /** Keep a saved stack under `path`. */
  save(path, text) {
    if (this.storage) {
      try {
        this.storage.setItem(PREFIX + path, text);
        return;
      } catch (e) {
        // Storage can be full or switched off (a private window).
        throw new Error(`The browser would not store "${path}": ${e?.message ?? e}`);
      }
    }
    this.memory.set(path, text);
  }

  /**
   * The text of the stack file named `path`. Throws if there is none.
   * Every file the page knows is one namespace (STR-1): a file a script
   * wrote (`put ... into url`, `write ... to file`) opens as a stack too.
   */
  open(path) {
    if (this.written.has(path)) return new TextDecoder().decode(this.written.get(path));
    if (this.picked.has(path)) return this.picked.get(path);
    const stored = this.#stored(path);
    if (stored !== null) return stored;
    throw new Error(`No stack file named "${path}" (open it with the Open button first)`);
  }

  /**
   * `open stack` (SFM, OXT-5): a stack file's bytes, so a binary stack
   * (`.oxtstack`, `.livecode`, `.rev`) reaches the engine whole; text
   * stacks are their UTF-8.
   */
  openBytes(path) {
    if (this.written.has(path)) return this.written.get(path);
    if (this.pickedBytes.has(path)) return this.pickedBytes.get(path);
    return new TextEncoder().encode(this.open(path));
  }

  /**
   * Every file the page knows, sorted (FLD-2): picked, written, and saved,
   * each name once.
   */
  fileNames(folder = null) {
    let names = [...new Set([...this.picked.keys(), ...this.written.keys(), ...this.savedNames()])];
    // A folder under /preferences or /support (IDE-2) lists its own files,
    // by their names in it, as on a disk.
    const inside = keptFolder(folder);
    if (inside) names = names.filter((n) => n.startsWith(inside)).map((n) => n.slice(inside.length)).filter((n) => !n.includes("/"));
    return names.sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" }));
  }

  /**
   * `the detailed files` (FLD-3): each file's name, size in bytes, and,
   * for files this page picked or wrote, when (a saved stack's time isn't
   * kept).
   */
  fileDetails(folder = null) {
    const inside = keptFolder(folder) ?? "";
    return this.fileNames(folder).map((name) => {
      let size;
      try {
        size = this.readFile(inside + name).length;
      } catch {
        size = undefined;
      }
      return { name, size, modified: this.times.get(inside + name) };
    });
  }

  /** The names of the saved stacks, sorted. */
  savedNames() {
    const names = [...this.memory.keys()];
    if (this.storage) {
      for (let i = 0; i < this.storage.length; i++) {
        const key = this.storage.key(i);
        if (key?.startsWith(PREFIX)) names.push(key.slice(PREFIX.length));
      }
    }
    return [...new Set(names)].sort();
  }

  /** Forget a saved stack. */
  remove(path) {
    this.memory.delete(path);
    try {
      this.storage?.removeItem(PREFIX + path);
    } catch {
      // Nothing to remove.
    }
  }

  #stored(path) {
    if (this.memory.has(path)) return this.memory.get(path);
    try {
      return this.storage?.getItem(PREFIX + path) ?? null;
    } catch {
      return null;
    }
  }
}
