// loaded-fonts.mjs: fonts from files, given to the browser (FNT-9).
//
// The engine reads and keeps a font file (`start using font file`); its
// view lists each font with an address, and its bytes are asked for once.
// A browser keeps fonts a document at a time, so each window stacks are
// drawn in gets its own. Nothing is asked of the network, and the person's
// system never gets the font: it goes when the page does.

export class LoadedFonts {
  /** `documents()` gives every document stacks are drawn in; `changed()`
   *  is called when one has loaded that the browser took time for. */
  constructor(engine, documents, changed = () => {}) {
    this.engine = engine;
    this.documents = documents;
    this.changed = changed;
    /** By the view's address, `3.0`: { font, bytes, url, faces }, where
     *  `faces` has each document's. */
    this.kept = new Map();
    /** How often what can be drawn has changed: put in the view, so that
     *  it is drawn again then. */
    this.count = 0;
  }

  /** Take the fonts of a view from the engine. */
  fill(view) {
    const fonts = view.fonts ?? {};
    delete view.fonts;
    this.use(fonts);
    if (this.count) view.fontCount = this.count;
    return view;
  }

  /** Have the browser know these fonts, by address, and no others. */
  use(fonts) {
    for (const [address, kept] of this.kept) {
      if (address in fonts) continue;
      this.#drop(kept);
      this.kept.delete(address);
    }
    const addresses = Object.keys(fonts);
    if (!addresses.length) return;
    const documents = this.documents();
    for (const address of addresses) {
      let kept = this.kept.get(address);
      if (!kept) {
        kept = { font: fonts[address], bytes: this.engine.fontBytes(address), url: null, faces: new Map() };
        this.kept.set(address, kept);
        this.count++;
      }
      for (const doc of documents) if (!kept.faces.has(doc)) kept.faces.set(doc, this.#give(doc, kept));
      for (const doc of kept.faces.keys()) if (!documents.includes(doc)) kept.faces.delete(doc);
    }
  }

  #give(doc, { font, bytes }) {
    const Face = doc.defaultView?.FontFace;
    if (!Face || !bytes) return [];
    return namesOf(font).map((family) => {
      // The name as it is; an older browser reads it as CSS, where one such
      // as "Runes 2" needs quotes.
      let face;
      try {
        face = new Face(family, bytes, styleOf(font));
      } catch {
        face = new Face(JSON.stringify(family), bytes, styleOf(font));
      }
      doc.fonts.add(face);
      if (face.status !== "loaded") {
        const done = () => {
          this.count++;
          this.changed();
        };
        // One the browser refuses is drawn in a stand-in, as one not there.
        face.load().then(done, () => {});
      }
      return face;
    });
  }

  #drop({ faces }) {
    for (const [doc, list] of faces) for (const face of list) doc.fonts?.delete(face);
    this.count++;
  }

  /** Until these have loaded, text measured is measured in a stand-in. */
  async loaded() {
    const all = [...this.kept.values()].flatMap((kept) => [...kept.faces.values()].flat());
    await Promise.all(all.filter((face) => face.status === "loading").map((face) => face.loaded.catch(() => {})));
  }

  /** The fonts as CSS, for a picture of `markup`, which can't use those of
   *  the page it is made in. Only those it names: a font may be large. */
  css(markup) {
    const rules = [];
    for (const kept of this.kept.values()) {
      for (const family of namesOf(kept.font)) {
        if (!kept.bytes || !markup.includes(family)) continue;
        kept.url ??= `data:font/sfnt;base64,${base64(kept.bytes)}`;
        const { weight, style } = styleOf(kept.font);
        rules.push(`@font-face { font-family: ${JSON.stringify(family)}; font-weight: ${weight}; font-style: ${style}; src: url("${kept.url}"); }`);
      }
    }
    return rules.join("\n");
  }

  /** The engine is done with. */
  close() {
    for (const kept of this.kept.values()) this.#drop(kept);
    this.kept.clear();
  }
}

/** Both of its names (FNT-8), as textFont gives them to CSS: without the
 *  characters it leaves out (fontStack). */
const namesOf = ({ family, also }) => [family, also].filter(Boolean).map((name) => String(name).replace(/["\\]/g, ""));

function styleOf({ weight, italic }) {
  const [low, high] = String(weight).split(" ");
  return { weight: low === high ? low : `${low} ${high}`, style: italic === true || italic === "true" ? "italic" : "normal" };
}

function base64(bytes) {
  let text = "";
  for (let at = 0; at < bytes.length; at += 0x8000) text += String.fromCharCode(...bytes.subarray(at, at + 0x8000));
  return btoa(text);
}
