// fonts.mjs: which fonts this browser can show, and what to show instead
// of a font that isn't there (FNT-1, FNT-2).

/** Fonts that stand in for one another, by kind; the last is the generic. */
const FALLBACKS = {
  sans: ["system-ui", "Helvetica Neue", "Segoe UI", "Roboto", "Noto Sans", "DejaVu Sans", "Liberation Sans", "Arial", "sans-serif"],
  serif: ["Times New Roman", "Times", "Noto Serif", "DejaVu Serif", "Liberation Serif", "serif"],
  mono: ["ui-monospace", "Menlo", "Consolas", "DejaVu Sans Mono", "Liberation Mono", "Courier New", "monospace"],
};

/** CSS's own names, which must not be quoted. */
const GENERIC = new Set([
  "sans-serif", "serif", "monospace", "cursive", "fantasy", "system-ui",
  "ui-monospace", "ui-serif", "ui-sans-serif", "ui-rounded",
]);

/** Fonts looked for when the browser can't list its fonts. */
const COMMON_FONTS = [
  // macOS
  "American Typewriter", "Andale Mono", "Arial", "Arial Black", "Arial Narrow", "Arial Rounded MT Bold", "Avenir",
  "Avenir Next", "Baskerville", "Big Caslon", "Bodoni 72", "Bradley Hand", "Brush Script MT", "Chalkboard",
  "Chalkboard SE", "Chalkduster", "Charter", "Cochin", "Comic Sans MS", "Copperplate", "Courier", "Courier New",
  "Didot", "Futura", "Geneva", "Georgia", "Gill Sans", "Helvetica", "Helvetica Neue", "Herculanum", "Hoefler Text",
  "Impact", "Lucida Grande", "Luminari", "Marker Felt", "Menlo", "Monaco", "Noteworthy", "Optima", "Palatino",
  "Papyrus", "Phosphate", "Rockwell", "Skia", "Snell Roundhand", "Tahoma", "Times", "Times New Roman",
  "Trattatello", "Trebuchet MS", "Verdana", "Zapfino",
  // Windows
  "Bahnschrift", "Book Antiqua", "Bookman Old Style", "Calibri", "Cambria", "Candara", "Cascadia Code",
  "Cascadia Mono", "Century Gothic", "Consolas", "Constantia", "Corbel", "Ebrima", "Franklin Gothic Medium",
  "Gabriola", "Garamond", "Ink Free", "Lucida Console", "Lucida Sans Unicode", "Microsoft Sans Serif",
  "Palatino Linotype", "Segoe Print", "Segoe Script", "Segoe UI", "Sylfaen",
  // Linux
  "Cantarell", "DejaVu Sans", "DejaVu Sans Mono", "DejaVu Serif", "Fira Code", "Fira Sans", "FreeMono", "FreeSans",
  "FreeSerif", "Inter", "Liberation Mono", "Liberation Sans", "Liberation Serif", "Noto Sans", "Noto Sans Mono",
  "Noto Serif", "Open Sans", "Roboto", "Source Code Pro", "Ubuntu", "Ubuntu Mono",
  // Classic Mac OS
  "Charcoal", "Chicago", "New York",
];

/** The kind of font a name suggests, for choosing a stand-in. */
function fontKind(name) {
  const n = name.toLowerCase();
  if (/mono|courier|consol|menlo|monaco|typewriter|terminal|fixed|\bcode\b/.test(n)) return "mono";
  if (/sans|grotesk|gothic/.test(n)) return "sans";
  if (/serif|times|roman|georgia|garamond|palatino|baskerville|bodoni|caslon|didot|cambria|antiqua|bookman|new york|charter|hoefler|century|constantia|cochin/.test(n)) return "serif";
  return "sans";
}

/**
 * A textFont as CSS (FNT-2): the font asked for, then others of its kind,
 * so a stack from another system still looks about right. Names may be a
 * comma list. Names in parentheses, such as `(Menu)` or `(Default)`, name
 * a font by its use and are the system's font (FNT-4); as fonts of their
 * own, they stop an owner's font showing through.
 */
/** The fonts each font named for its use stands for (FNT-5), by use in
 *  lower case, from the engine's pseudoFonts. */
let pseudoFonts = {};

/** Takes the view's pseudoFonts; whether they changed. */
export function setPseudoFonts(given) {
  const next = {};
  for (const [use, fonts] of Object.entries(given ?? {})) {
    if (String(fonts ?? "").trim()) next[use.toLowerCase()] = String(fonts);
  }
  const changed = JSON.stringify(next) !== JSON.stringify(pseudoFonts);
  if (changed) pseudoFonts = next;
  return changed;
}

/** The pseudoFonts taken last: the same object until they change. */
export const pseudoFontsNow = () => pseudoFonts;

export function fontStack(textFont) {
  const names = String(textFont ?? "").split(",").map((n) => n.trim().replace(/^["']|["']$/g, "")).filter(Boolean);
  if (!names.length) return "";
  const out = [];
  const add = (name) => {
    const css = GENERIC.has(name.toLowerCase()) ? name.toLowerCase() : `"${name.replace(/["\\]/g, "")}"`;
    if (!out.includes(css)) out.push(css);
  };
  // A font named for its use (FNT-4) is the fonts the pseudoFonts give it,
  // tried in order (FNT-5), then the system's, as for one not there.
  const named = names.flatMap((n) => {
    const use = /^\((.*)\)$/.exec(n);
    if (!use) return [n];
    const fonts = pseudoFonts[use[1].trim().toLowerCase()] ?? "";
    return fonts.split(",").map((f) => f.trim().replace(/^["']|["']$/g, "")).filter(Boolean);
  });
  // `monospace` means the system's best one, not the browser's old default.
  for (const n of named) if (!["sans-serif", "serif", "monospace"].includes(n.toLowerCase())) add(n);
  FALLBACKS[fontKind(named[0] ?? names[0])].forEach(add);
  return out.join(", ");
}

/**
 * The common fonts this browser can show, found by measuring: text in a
 * font that isn't there comes out exactly as wide as in the fallback.
 */
export function detectFonts(doc) {
  const c = doc.createElement("canvas").getContext("2d");
  if (!c) return [];
  const text = "mmmmmmmmmmlli WQ@#019";
  const width = (font) => {
    c.font = `72px ${font}`;
    return c.measureText(text).width;
  };
  const bases = ["monospace", "serif", "sans-serif"].map((b) => [b, width(b)]);
  return COMMON_FONTS.filter((name) => bases.some(([b, w]) => width(`"${name}", ${b}`) !== w)).sort(byName);
}

const byName = (a, b) => a.toLowerCase().localeCompare(b.toLowerCase());

/** Can this browser list every installed font, if the person allows it? */
export function canListFonts() {
  return typeof globalThis.queryLocalFonts === "function";
}

/** Has the person already allowed it, so that nothing would be asked? */
export async function mayListFonts() {
  if (!canListFonts()) return false;
  try {
    return (await navigator.permissions.query({ name: "local-fonts" })).state === "granted";
  } catch {
    return false;
  }
}

/** Every installed font family. The browser asks the person first. */
export async function listFonts() {
  const fonts = await globalThis.queryLocalFonts();
  return [...new Set(fonts.map((f) => f.family))].filter((n) => !n.startsWith(".")).sort(byName);
}

/**
 * FNT-6: a text size in pixels, times the page's text scale
 * (`--xt-text-scale`, 1 unless the browser zooms text alone), so a stack's
 * text keeps the size its layout was made for.
 */
export function scaledPx(px) {
  return `calc(${px}px * var(--xt-text-scale, 1))`;
}

/**
 * FNT-6: how much bigger than asked this browser draws text, as Firefox
 * does with View > Zoom > Zoom Text Only: a line in a 100px font, measured
 * in the page and on a canvas, which text zoom leaves alone. 100px is above
 * any minimum font size. `minimum`: text asked for at 6px comes out bigger
 * than the zoom alone makes it, as a minimum font size does; that can't be
 * undone, only told.
 */
export function measureTextZoom(doc) {
  const sample = "mmmmmmmmmmlliWQ";
  const canvas = doc.createElement("canvas").getContext?.("2d");
  if (!canvas || !doc.body) return { zoom: 1, minimum: false };
  const widths = (px) => {
    const probe = doc.createElement("span");
    probe.textContent = sample;
    // Its own size, so the page's scale doesn't change what is measured.
    probe.style.cssText = `position:absolute;left:-10000px;top:0;visibility:hidden;white-space:pre;font:${px}px monospace`;
    doc.body.append(probe);
    const page = probe.getBoundingClientRect().width;
    probe.remove();
    canvas.font = `${px}px monospace`;
    return [page, canvas.measureText(sample).width];
  };
  const [page, drawn] = widths(100);
  if (!page || !drawn) return { zoom: 1, minimum: false };
  const ratio = page / drawn;
  // Small differences are rounding, not zoom.
  const zoom = Math.abs(ratio - 1) < 0.03 ? 1 : ratio;
  const [small, smallDrawn] = widths(6);
  const minimum = smallDrawn > 0 && small / smallDrawn > zoom * 1.15;
  return { zoom, minimum };
}

/**
 * FNT-6: sets the page's text scale to undo the browser's text zoom, and
 * says what was found, for the page's one-time note.
 */
export function applyTextZoom(doc) {
  const found = measureTextZoom(doc);
  const scale = found.zoom === 1 ? "1" : String(1 / found.zoom);
  if (doc.documentElement.style.getPropertyValue("--xt-text-scale") !== scale) {
    doc.documentElement.style.setProperty("--xt-text-scale", scale);
  }
  return found;
}
