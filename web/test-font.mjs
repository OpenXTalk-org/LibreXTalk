// test-font.mjs: a font made for the tests, so no one's font is in the
// project: 100 units to the em, and every letter of `letters` a box as wide
// as the em, which no other font's are.

import { fontFile, nameTable, words } from "../tools/font-file.mjs";

export function testFont(family, { first = 65, last = 90, weight = 400 } = {}) {
  const box = [...words(1, 0, 0, 100, 80, 3, 0), 1, 1, 1, 1, ...words(0, 0, 100, 0), ...words(0, 80, 0, -80), 0, 0];
  const count = last - first + 1;
  const tables = {
    "OS/2": [
      ...words(4, 100, weight, 5, 0, 50, 50, 0, 0, 50, 50, 0, 0, 5, 50, 0), ...Array(10).fill(0), ...Array(16).fill(0),
      ...[..."TEST"].map((c) => c.charCodeAt(0)), ...words(0x40, first, last, 80, -20, 0, 80, 20), ...Array(8).fill(0), ...words(50, 80, 0, 32, 1),
    ],
    // Segments: the letters, each looked up in the list at the end, which
    // has glyph 1 for all; and the one every font ends with.
    cmap: words(0, 1, 3, 1, 0, 12, 4, 32 + 2 * count, 0, 4, 4, 1, 0, last, 0xffff, 0, first, 0xffff, 0, 1, 4, 0, ...Array(count).fill(1)),
    glyf: box,
    head: [...words(1, 0, 1, 0, 0, 0, 0x5f0f, 0x3cf5, 0, 100), ...Array(16).fill(0), ...words(0, 0, 100, 80, 0, 8, 2, 0, 0)],
    hhea: [...words(1, 0, 80, -20, 0, 100), ...Array(22).fill(0), ...words(2)],
    hmtx: words(100, 0, 100, 0),
    loca: words(0, 0, box.length / 2),
    maxp: words(1, 0, 2, 4, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0),
    name: nameTable(family),
    post: [...words(3, 0, 0, 0, 0, 0), ...Array(20).fill(0)],
  };
  return fontFile(tables);
}
