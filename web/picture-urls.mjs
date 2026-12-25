// picture-urls.mjs: a stack's larger pictures as Blob URLs (IMG-23).
//
// The engine gives a picture of APART_FROM bytes or more apart from the
// view, by a number that stands for its bytes: equal pictures have the same
// one, and a changed picture a new one. Here each number gets one Blob URL,
// so a redraw carries a short address instead of the picture as base64.
//
// How long a URL lives: from the first view with its picture until no view
// has it and nothing on the page shows it. Both, because the page can show
// an older view than the last one: while the screen is locked, while new
// pictures load, or in a visual effect, which draws the card as it was. A
// URL out of the view is therefore looked for in the page's documents a
// second later, and revoked if no <img> has it. Only <img> elements get
// these URLs. The one CSS use, an image's centerRect (IMG-18), is on the
// <img> itself; patterns and cursors are data: URLs.
//
// These URLs mean nothing outside this page, so they are only in the view
// the page draws. The engine never sees one: what scripts read, what is
// saved or exported, and snapshots have the picture itself or a data: URL.

/** Smaller pictures stay in the view as data: URLs: for icons and the like
 *  a Blob each costs more than the text saves. In bytes. */
export const APART_FROM = 4096;

const LOOK_AGAIN_MS = 1000;

export class PictureUrls {
  /** `documents()` gives every document stacks are drawn in. */
  constructor(engine, documents) {
    this.engine = engine;
    this.documents = documents;
    /** By the view's address, `picture:7`: { url, image, dropped }. */
    this.kept = new Map();
    this.timer = null;
    engine.picturesApart(APART_FROM);
  }

  /** Put the URLs in a view from the engine, and let go of those it no
   *  longer has. */
  fill(view) {
    const pictures = view.pictures ?? {};
    delete view.pictures;
    for (const [address, type] of Object.entries(pictures)) {
      if (!this.kept.has(address)) this.kept.set(address, this.#make(address, type));
    }
    if (Object.keys(pictures).length) this.#fillIn(view);
    let dropped = false;
    for (const [address, picture] of this.kept) {
      picture.dropped = !(address in pictures);
      dropped ||= picture.dropped;
    }
    if (dropped) this.#lookLater();
    return view;
  }

  /** While pictures of the last view load, a promise for when they have
   *  (or can't be); null when none is loading. */
  loading() {
    const waits = [...this.kept.values()].filter((p) => !p.dropped && p.image && !p.image.complete);
    if (!waits.length) return null;
    const loaded = ({ image }) =>
      new Promise((done) => ["load", "error"].forEach((how) => image.addEventListener(how, done, { once: true })));
    return Promise.all(waits.map(loaded));
  }

  /** The engine is done with: its pictures go once they aren't shown. */
  close() {
    for (const picture of this.kept.values()) picture.dropped = true;
    if (this.kept.size) this.#lookLater();
  }

  #make(address, type) {
    const url = URL.createObjectURL(new Blob([this.engine.pictureApart(address)], { type }));
    // Kept as long as the URL: while one element has the picture loaded,
    // the browser gives it to the next one at once, so redraws don't blink.
    const image = typeof Image === "function" ? new Image() : null;
    if (image) image.src = url;
    return { url, image, dropped: false };
  }

  /** The addresses are in objects' `src` and `icons` only; `props` is the
   *  stack's own, and may be long, so it isn't looked in. */
  #fillIn(value) {
    const url = (address) => this.kept.get(address)?.url ?? address;
    if (value.src) value.src = url(value.src);
    for (const name of Object.keys(value.icons ?? {})) value.icons[name] = url(value.icons[name]);
    for (const [key, inner] of Object.entries(value)) {
      if (key !== "props" && key !== "icons" && inner && typeof inner === "object") this.#fillIn(inner);
    }
  }

  #lookLater() {
    this.timer ??= setTimeout(() => {
      this.timer = null;
      this.revokeUnused();
    }, LOOK_AGAIN_MS);
  }

  /** Revoke the URLs that neither the view nor the page has any more. */
  revokeUnused() {
    const shown = new Set(this.documents().flatMap((doc) => [...doc.images].map((img) => img.src)));
    let left = false;
    for (const [address, picture] of this.kept) {
      if (!picture.dropped) continue;
      // One still loading is waited for too.
      if (shown.has(picture.url) || (picture.image && !picture.image.complete)) {
        left = true;
        continue;
      }
      URL.revokeObjectURL(picture.url);
      this.kept.delete(address);
    }
    if (left) this.#lookLater();
  }
}
