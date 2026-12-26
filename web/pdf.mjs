// pdf.mjs: write a PDF file whose pages are pictures (PRN-6). Only what
// that needs of the format, from the published specification (ISO 32000):
// a list of numbered objects, then a table of where each one starts.

const bytes = (text) => new TextEncoder().encode(text);

/** Text for the file's description: UTF-16, so any language works. */
function pdfText(text) {
  let hex = "FEFF";
  for (let i = 0; i < text.length; i++) hex += text.charCodeAt(i).toString(16).padStart(4, "0").toUpperCase();
  return `<${hex}>`;
}

/** Packed as PDF's FlateDecode expects it (zlib's format). */
async function deflate(data) {
  const packed = new Blob([data]).stream().pipeThrough(new CompressionStream("deflate"));
  return new Uint8Array(await new Response(packed).arrayBuffer());
}

/** One page's picture from a canvas: red, green, and blue, packed. */
export async function pagePicture(canvas) {
  const { width, height } = canvas;
  const { data } = canvas.getContext("2d").getImageData(0, 0, width, height);
  const rgb = new Uint8Array(width * height * 3);
  for (let from = 0, to = 0; from < data.length; from += 4) {
    rgb[to++] = data[from];
    rgb[to++] = data[from + 1];
    rgb[to++] = data[from + 2];
  }
  return { width, height, packed: await deflate(rgb) };
}

/**
 * The file. `paper` is [width, height] in points; `pages` are from
 * `pagePicture`, or null for a blank page; `about` has any of Title,
 * Author, Subject, Keywords, Creator, and Producer, in any case.
 */
export function writePdf(paper, pages, about = {}) {
  const chunks = [];
  let length = 0;
  const add = (part) => {
    const data = typeof part === "string" ? bytes(part) : part;
    chunks.push(data);
    length += data.length;
  };
  const starts = [];
  const object = (number, ...parts) => {
    starts[number] = length;
    add(`${number} 0 obj\n`);
    parts.forEach(add);
    add("\nendobj\n");
  };
  const stream = (number, dict, data) => object(number, `<< ${dict} /Length ${data.length} >>\nstream\n`, data, "\nendstream");
  // 1 the catalog, 2 the list of pages, 3 the description, then three for
  // each page: itself, what draws it, and its picture.
  const at = (i) => 4 + i * 3;
  // The second line says that the file isn't plain text.
  add("%PDF-1.4\n");
  add(new Uint8Array([0x25, 0xe2, 0xe3, 0xcf, 0xd3, 0x0a]));
  object(1, "<< /Type /Catalog /Pages 2 0 R >>");
  object(2, `<< /Type /Pages /Count ${pages.length} /Kids [${pages.map((_, i) => `${at(i)} 0 R`).join(" ")}] >>`);
  const known = ["Title", "Author", "Subject", "Keywords", "Creator", "Producer"];
  const given = Object.entries(about).flatMap(([key, value]) => {
    const name = known.find((k) => k.toLowerCase() === key.toLowerCase());
    return name && String(value) ? [`/${name} ${pdfText(String(value))}`] : [];
  });
  object(3, `<< ${given.join(" ")} >>`);
  const [width, height] = paper;
  pages.forEach((picture, i) => {
    const n = at(i);
    const uses = picture ? `<< /XObject << /P ${n + 2} 0 R >> >>` : "<< >>";
    object(n, `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${width} ${height}] /Resources ${uses} /Contents ${n + 1} 0 R >>`);
    stream(n + 1, "", bytes(picture ? `q ${width} 0 0 ${height} 0 0 cm /P Do Q` : ""));
    if (picture) {
      stream(n + 2, `/Type /XObject /Subtype /Image /Width ${picture.width} /Height ${picture.height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode`, picture.packed);
    } else {
      object(n + 2, "null");
    }
  });
  const table = length;
  add(`xref\n0 ${starts.length}\n0000000000 65535 f \n`);
  for (const start of starts.slice(1)) add(`${String(start).padStart(10, "0")} 00000 n \n`);
  add(`trailer\n<< /Size ${starts.length} /Root 1 0 R /Info 3 0 R >>\nstartxref\n${table}\n%%EOF\n`);
  const file = new Uint8Array(length);
  let to = 0;
  for (const chunk of chunks) {
    file.set(chunk, to);
    to += chunk.length;
  }
  return file;
}
