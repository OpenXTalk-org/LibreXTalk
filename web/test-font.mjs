// test-font.mjs: a font made for the tests, so no one's font is in the
// project: 100 units to the em, and every letter of `letters` a box as wide
// as the em, which no other font's are.

const words = (...list) => list.flatMap((n) => [(n >> 8) & 255, n & 255]);

export function testFont(family, { first = 65, last = 90, weight = 400 } = {}) {
  const box = [...words(1, 0, 0, 100, 80, 3, 0), 1, 1, 1, 1, ...words(0, 0, 100, 0), ...words(0, 80, 0, -80), 0, 0];
  const text = (s) => [...s].flatMap((c) => words(c.charCodeAt(0)));
  const names = [[1, family], [2, "Regular"], [3, family], [4, family], [5, "Version 1"], [6, family.replace(/\W/g, "")]];
  const records = [];
  const strings = [];
  for (const [number, s] of names) {
    records.push(...words(3, 1, 0x409, number, s.length * 2, strings.length));
    strings.push(...text(s));
  }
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
    name: [...words(0, names.length, 6 + records.length), ...records, ...strings],
    post: [...words(3, 0, 0, 0, 0, 0), ...Array(20).fill(0)],
  };
  const tags = Object.keys(tables);
  const head = words(1, 0, tags.length, 128, 3, tags.length * 16 - 128);
  const body = [];
  const u32 = (n) => words(Math.floor(n / 65536), n % 65536);
  const sum = (data) => {
    let total = 0;
    for (let i = 0; i < data.length; i += 4) total = (total + (((data[i] ?? 0) << 24) >>> 0) + ((data[i + 1] ?? 0) << 16) + ((data[i + 2] ?? 0) << 8) + (data[i + 3] ?? 0)) % 2 ** 32;
    return total;
  };
  for (const tag of tags) {
    const data = tables[tag];
    head.push(...[...tag].map((c) => c.charCodeAt(0)), ...u32(sum(data)), ...u32(12 + 16 * tags.length + body.length), ...u32(data.length));
    body.push(...data);
    while (body.length % 4) body.push(0);
  }
  return Uint8Array.from([...head, ...body]);
}
