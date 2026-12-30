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
// Folders made with `create folder` (VFS-1); those in the kept folders are
// kept in the browser's storage too.
const FOLDER = "librextalk:folder:";
/** The folders `specialFolderPath` names in a page (IDE-2): what a script
 *  writes under them outlives the page. */
export const KEPT_FOLDERS = { preferences: "/preferences", support: "/support" };

/** Whether a file is in one of the kept folders. */
function kept(path) {
  return Object.values(KEPT_FOLDERS).some((folder) => path.startsWith(folder + "/"));
}

/** A folder's path without its last slash; the top is "" (VFS-1). Plain
 *  names (picked files, saved stacks) are at the top, as `/name` is. */
function folderPath(path) {
  const p = rooted(String(path ?? "").replace(/\/+$/, ""));
  return p === "/" ? "" : p;
}

/** A name from the top: "/" first, so `palettes/x` and `/palettes/x` are
 *  the same file (VFS-2). */
function rooted(name) {
  return name === "" || name.startsWith("/") ? name : `/${name}`;
}

/** The folder a file or folder is in: "" for the top. */
export function parentOf(path) {
  const p = folderPath(rooted(String(path ?? "")));
  const at = p.lastIndexOf("/");
  return at <= 0 ? "" : p.slice(0, at);
}

function keptText(bytes) {
  let text = "";
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
}

function keptBytes(text) {
  return Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
}

/** A file's bytes for an element to load. Browsers know pictures, sounds,
 *  and movies by their first bytes, but SVG only by its type. */
export function mediaBlob(name, bytes) {
  return new Blob([bytes], /\.svg$/i.test(name) ? { type: "image/svg+xml" } : {});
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
    this.folders = new Set(); // folders made with `create folder` (VFS-1)
    // What earlier visits wrote in the kept folders (IDE-2).
    try {
      for (let i = 0; i < (storage?.length ?? 0); i++) {
        const key = storage.key(i);
        if (key?.startsWith(KEPT)) this.written.set(key.slice(KEPT.length), keptBytes(storage.getItem(key)));
        if (key?.startsWith(FOLDER)) this.folders.add(key.slice(FOLDER.length));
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
    path = this.#key(path);
    if (this.written.has(path)) return this.written.get(path);
    if (this.pickedBytes.has(path)) return this.pickedBytes.get(path);
    const text = this.picked.has(path) ? this.picked.get(path) : this.#stored(path);
    if (text !== null && text !== undefined) return new TextEncoder().encode(text);
    throw new Error(`No file named "${path}" (choose it with answer file first)`);
  }

  /**
   * An address a video or audio element can play (PRT-11), or an image can
   * show (MED-9): a web or data address as it is, a picked or written file
   * as a blob address, and any other name as it is, for a file beside the
   * page.
   */
  mediaUrl(name) {
    if (/^(https?|data|blob):/i.test(name)) return name;
    const given = name;
    name = this.#key(name);
    // Scripts write files from the default folder, "/" at first (FLD-1).
    if (!this.#known(name) && !name.startsWith("/")) name = `/${name}`;
    const bytes = this.written.get(name) ?? this.pickedBytes.get(name);
    if (!bytes) return given;
    this.blobs ??= new Map();
    if (!this.blobs.has(name)) this.blobs.set(name, URL.createObjectURL(mediaBlob(given, bytes)));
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
    // VFS-1: as on a disk, a file goes in a folder that is there.
    if (!this.exists(parentOf(path), true)) throw new Error(`Can't write "${path}": the folder it goes in doesn't exist`);
    if (this.exists(path, true)) throw new Error(`Can't write "${path}": it is a folder, not a file`);
    path = this.#key(path);
    const before = append && this.written.has(path) ? this.written.get(path) : new Uint8Array(0);
    const all = new Uint8Array(before.length + bytes.length);
    all.set(before);
    all.set(bytes, before.length);
    this.written.set(path, all);
    // `mediaUrl` made an address for the old contents.
    this.blobs?.delete(path);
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
   * Keep a stack saved in a binary format (OXT-20), such as OpenXTalk's:
   * as a file the page's scripts and `open stack` read, and in the
   * browser's storage, as the IDE's files are kept, so it outlives the page.
   */
  saveBytes(path, bytes) {
    path = this.#key(path);
    this.written.set(path, bytes);
    this.times.set(path, Math.floor(Date.now() / 1000));
    if (this.storage) {
      try {
        this.storage.setItem(KEPT + path, keptText(bytes));
      } catch (e) {
        throw new Error(`The browser would not store "${path}": ${e?.message ?? e}`);
      }
    }
  }

  /**
   * The text of the stack file named `path`. Throws if there is none.
   * Every file the page knows is one namespace (STR-1): a file a script
   * wrote (`put ... into url`, `write ... to file`) opens as a stack too.
   */
  open(path) {
    path = this.#key(path);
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
    path = this.#key(path);
    if (this.written.has(path)) return this.written.get(path);
    if (this.pickedBytes.has(path)) return this.pickedBytes.get(path);
    return new TextEncoder().encode(this.open(path));
  }

  /**
   * Every file the page knows, sorted (FLD-2): picked, written, and saved,
   * each name once.
   */
  fileNames(folder = null) {
    // VFS-1: the files directly in the folder, by their names in it, as on
    // a disk; the top has the plain names and the `/name` ones.
    const p = folderPath(folder);
    const names = this.#everything()
      .map(rooted)
      .filter((n) => parentOf(n) === p)
      .map((n) => n.slice(p.length + 1));
    return [...new Set(names)].sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" }));
  }

  /**
   * `the detailed files` (FLD-3): each file's name, size in bytes, and,
   * for files this page picked or wrote, when (a saved stack's time isn't
   * kept).
   */
  fileDetails(folder = null) {
    const p = folderPath(folder);
    return this.fileNames(folder).map((name) => {
      const inside = `${p}/`;
      let size;
      try {
        size = this.readFile(inside + name).length;
      } catch {
        size = undefined;
      }
      return { name, size, modified: this.times.get(inside + name) };
    });
  }

  /**
   * Is there a file (or, with `folder`, a folder) at this path (URL-4,
   * VFS-1)? The top and the kept folders always are; a folder is there
   * once made, or while something is in it.
   */
  exists(path, folder = false) {
    if (!folder) return this.#known(this.#key(path));
    const p = folderPath(path);
    if (p === "" || Object.values(KEPT_FOLDERS).includes(p) || this.folders.has(p)) return true;
    const inside = p + "/";
    return this.#everything().some((name) => rooted(name).startsWith(inside));
  }

  /** `create folder` (URL-5, VFS-1): with the folders above it, like
   *  `mkdir -p`, as `xt` does. */
  makeFolder(path) {
    const p = folderPath(path);
    if (this.exists(p)) throw new Error(`Can't make the folder "${path}": it is a file`);
    for (let at = p; at !== ""; at = parentOf(at)) {
      if (this.exists(at)) throw new Error(`Can't make the folder "${path}": part of the path is a file, not a folder`);
      this.folders.add(at);
      if (kept(at + "/") && this.storage) {
        try {
          this.storage.setItem(FOLDER + at, "");
        } catch {
          // Full or switched off: it lasts as long as the page.
        }
      }
    }
  }

  /** `delete file`, `delete folder` (URL-9, VFS-1): a folder only when
   *  empty; the top and the kept folders stay. */
  deletePath(path, folder = false) {
    if (!folder) {
      if (!this.exists(path)) throw new Error(`Can't delete "${path}": there is no such file or folder`);
      path = this.#key(path);
      this.written.delete(path);
      this.picked.delete(path);
      this.pickedBytes.delete(path);
      this.times.delete(path);
      this.remove(path);
      try {
        this.storage?.removeItem(KEPT + path);
      } catch {
        // Nothing kept.
      }
      return;
    }
    const p = folderPath(path);
    if (!this.exists(p, true)) throw new Error(`Can't delete "${path}": there is no such file or folder`);
    if (p === "" || Object.values(KEPT_FOLDERS).includes(p)) throw new Error(`Can't delete "${path}": the page keeps this folder`);
    const inside = p + "/";
    if (this.#everything().some((name) => rooted(name).startsWith(inside)) || [...this.folders].some((f) => f.startsWith(inside))) {
      throw new Error(`Can't delete "${path}": the folder isn't empty`);
    }
    this.folders.delete(p);
    try {
      this.storage?.removeItem(FOLDER + p);
    } catch {
      // Nothing kept.
    }
  }

  /**
   * `rename` (SYS-2), as on a Mac or Linux disk: a file already at `to` is
   * written over, and so is an empty folder by a folder. What the browser's
   * storage keeps moves with it. The new copy is made before the old one
   * goes, so a full storage loses nothing.
   */
  renamePath(path, to) {
    const cant = (why) => new Error(`Can't rename "${path}" to "${to}": ${why}`);
    const from = folderPath(path);
    const target = folderPath(to);
    const isFolder = !this.exists(path);
    if (isFolder && !this.exists(from, true)) throw cant("there is no such file or folder");
    if (from === target) return;
    if (!this.exists(parentOf(target), true)) throw cant("the folder it goes in doesn't exist");
    if (!isFolder) {
      if (this.exists(target, true)) throw cant("a folder has that name");
      this.#moveFile(this.#key(path), this.#key(to));
      return;
    }
    const keeps = (p) => p === "" || Object.values(KEPT_FOLDERS).includes(p);
    if (keeps(from) || keeps(target)) throw cant("the page keeps this folder");
    if (target.startsWith(from + "/")) throw cant("a folder can't go inside itself");
    if (this.exists(target)) throw cant("a file has that name");
    const within = (name, p) => rooted(name).startsWith(p + "/");
    const files = this.#everything();
    if (files.some((name) => within(name, target)) || [...this.folders].some((f) => within(f, target))) {
      throw cant("the folder there isn't empty");
    }
    const folders = [...this.folders].filter((f) => f === from || within(f, from));
    this.makeFolder(target);
    for (const f of folders) this.makeFolder(target + f.slice(from.length));
    for (const name of files.filter((n) => within(n, from))) {
      this.#moveFile(name, target + rooted(name).slice(from.length));
    }
    for (const f of folders) {
      this.folders.delete(f);
      this.#unstore(FOLDER + f);
    }
  }

  /** Move all the store has of a file to another name, over what is there. */
  #moveFile(from, to) {
    const saved = this.#stored(from);
    const bytes = this.written.get(from);
    let wasKept = false;
    try {
      wasKept = (this.storage?.getItem(KEPT + from) ?? null) !== null;
    } catch {
      // Storage is off.
    }
    if (saved !== null) this.save(to, saved);
    const keep = bytes !== undefined && (wasKept || kept(to)) && this.storage;
    if (keep) {
      try {
        this.storage.setItem(KEPT + to, keptText(bytes));
      } catch (e) {
        throw new Error(`The browser would not keep "${to}": ${e?.message ?? e}`);
      }
    }
    // What was there before goes, whatever kind of file it was.
    if (saved === null) this.remove(to);
    if (!keep) this.#unstore(KEPT + to);
    for (const map of [this.written, this.picked, this.pickedBytes, this.times]) {
      if (map.has(from)) map.set(to, map.get(from));
      else map.delete(to);
      map.delete(from);
    }
    // `mediaUrl` made addresses for the old contents.
    this.blobs?.delete(from);
    this.blobs?.delete(to);
    this.remove(from);
    this.#unstore(KEPT + from);
  }

  #unstore(key) {
    try {
      this.storage?.removeItem(key);
    } catch {
      // Nothing kept.
    }
  }

  /** `the tempName` (SYS-4): a name at the top no file has; files there
   *  last as long as the page. */
  tempName() {
    let name;
    do {
      name = `/tmp.${Math.random().toString(36).slice(2, 10)}`;
    } while (this.exists(name));
    return name;
  }

  /** The folders directly in a folder (`the folders`, FLD-2, VFS-1),
   *  sorted: made ones, the kept ones at the top, and any a file is in. */
  folderNames(folder = null) {
    const p = folderPath(folder);
    const found = new Set();
    const add = (path) => {
      for (let at = path; at !== ""; at = parentOf(at)) {
        if (parentOf(at) === p) found.add(at.slice(p.length + 1));
      }
    };
    for (const f of this.folders) add(f);
    for (const k of Object.values(KEPT_FOLDERS)) add(k);
    for (const name of this.#everything()) add(parentOf(name));
    return [...found].sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" }));
  }

  /** The name a file is kept under: as given, or without its first "/"
   *  when it is kept by a plain name (VFS-2). */
  /** The one name a file goes by, however a script spells it. */
  fileKey(path) {
    return this.#key(path);
  }

  #key(path) {
    if (!path?.startsWith("/") || this.#known(path)) return path;
    const plain = path.slice(1);
    return this.#known(plain) ? plain : path;
  }

  #known(path) {
    return this.written.has(path) || this.picked.has(path) || this.pickedBytes.has(path) || this.#stored(path) !== null;
  }

  /** Every file's path the page knows. */
  #everything() {
    return [...new Set([...this.picked.keys(), ...this.written.keys(), ...this.savedNames()])];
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
