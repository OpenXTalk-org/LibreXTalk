// pictures.mjs: which of a pack's pictures a stack uses (PIC-2).
//
// Icons, patterns, cursors, and brushes that stacks ask for by number come in packs
// (web/pictures/), not in the engine. The development page has them all. A
// standalone carries only the ones its stack names, and their license only
// if there are any.

const KINDS = {
  icon: String.raw`(?:armed|hilite|disabled|visited|hover)?icon`,
  pattern: String.raw`\w*pattern|patterns|fillpat`,
  cursor: String.raw`(?:default)?cursor`,
  brush: "brush|eraser|spray",
};
/** The frames of the busy cursor. */
const BUSY = ["16", "17", "18", "19", "20", "21", "22", "23"];

/**
 * The part of `pack` that the stack file `text` uses: "" for none. Numbers
 * in properties, and in scripts that set them plainly. A script that works
 * one out, as in `set the icon of me to tIcon`, may ask for any, so all of
 * that kind are kept.
 */
export function usedPictures(pack, text) {
  const used = new Set();
  const all = new Set();
  for (const [kind, names] of Object.entries(KINDS)) {
    for (const m of text.matchAll(new RegExp(String.raw`\s(?:${names})="(\d+)"`, "gi"))) used.add(`${kind} ${m[1]}`);
    const sets = new RegExp(String.raw`\bset\b.*?\b(?:${names})\b.*?\bto\b(.*)$`, "i");
    const key = new RegExp(String.raw`\[\s*"(?:${names})"\s*\]`, "i");
    for (const line of text.split(/\r?\n|\r|;/)) {
      const value = sets.exec(line)?.[1].replace(/\s(?:--|#|\/\/).*$/, "").trim().replace(/^"(.*)"$/, "$1").toLowerCase();
      if (value === undefined) {
        // An array for `the properties` can name them too.
        if (key.test(line)) all.add(kind);
      } else if (/^\d+$/.test(value)) used.add(`${kind} ${value}`);
      else if (kind === "cursor" && /^[a-z]+$/.test(value) && CURSOR_NAMES.has(value)) {
        if (value === "busy") for (const n of BUSY) used.add(`cursor ${n}`);
      } else if (value !== "" && value !== "empty" && !/^the (?:short )?id of image\b/.test(value)) all.add(kind);
    }
  }
  // HCI-4: a HyperCard stack's icons 1 and 2 are the system's alerts.
  for (const [n, alert] of [[1, 997], [2, 995]]) if (used.has(`icon ${n}`)) used.add(`icon ${alert}`);
  // DLG-5: `answer error "No"` shows a picture.
  for (const [word, n] of [["error", 996], ["warning", 995], ["info(?:rmation)?", 997], ["question", 998]]) {
    if (new RegExp(String.raw`\b(?:answer|ask)\s+${word}\b`, "i").test(text)) used.add(`icon ${n}`);
  }
  // A script that chooses tools may paint with the brush, eraser, and spray
  // they start with.
  if (/\bchoose\b|\bset\s+(?:the\s+)?tool\b/i.test(text)) for (const n of [8, 2, 34]) used.add(`brush ${n}`);
  const lines = pack.split("\n");
  const kept = lines.filter((l) => {
    const [kind, number] = l.split("\t");
    return number !== undefined && !l.startsWith("#") && (all.has(kind) || used.has(`${kind} ${number}`));
  });
  return kept.length ? [...lines.filter((l) => l.startsWith("#")), ...kept, ""].join("\n") : "";
}

const CURSOR_NAMES = new Set(["none", "busy", "watch", "arrow", "cross", "hand", "ibeam", "plus", "help"]);

/** How many pictures a pack has. */
export const countPictures = (pack) => pack.split("\n").filter((l) => l && !l.startsWith("#")).length;
