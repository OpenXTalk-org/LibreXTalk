// font-file.mjs: puts a TrueType font file together from its tables. Used
// for the Tour's font (tour-font.mjs) and the tests' (web/test-font.mjs).

/** Numbers as the two bytes each that most of a font's tables are made of. */
export const words = (...list) => list.flatMap((n) => [(n >> 8) & 255, n & 255]);

/** The `name` table, in English: the family, and what follows from it. */
export function nameTable(family, more = []) {
  const names = [...more, [1, family], [2, "Regular"], [3, family], [4, family], [5, "Version 1"], [6, family.replace(/\W/g, "")]].sort((a, b) => a[0] - b[0]);
  const records = [];
  const strings = [];
  for (const [number, s] of names) {
    records.push(...words(3, 1, 0x409, number, s.length * 2, strings.length));
    strings.push(...[...s].flatMap((c) => words(c.charCodeAt(0))));
  }
  return [...words(0, names.length, 6 + records.length), ...records, ...strings];
}

/** The file: `tables` by tag, in the tags' alphabetical order. */
export function fontFile(tables) {
  const tags = Object.keys(tables);
  // The largest power of two in the count, as the format asks for.
  const power = Math.floor(Math.log2(tags.length));
  const search = 2 ** power;
  const head = words(1, 0, tags.length, search * 16, power, (tags.length - search) * 16);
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
