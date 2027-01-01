// fetch.mjs: web addresses with the browser's own fetch (URL-12), the page's
// side of the library `web` (crates/xt-core/src/web.rs). A native app uses
// the system's curl instead, which isn't held to the rules for pages.

const webBytes = (code) => Uint8Array.from(atob(code), (c) => c.charCodeAt(0));

function webCode(bytes) {
  let text = "";
  // In pieces: a function takes only so many arguments.
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
}

/** The reply as the engine reads it: see `WebReply::to_value`. */
function webReply(problem, headers = "", body = new Uint8Array()) {
  const head = new TextEncoder().encode(headers);
  const first = new TextEncoder().encode(`${problem.replace(/[\r\n]+/g, " ")}\n${head.length}\n`);
  const all = new Uint8Array(first.length + head.length + body.length);
  all.set(first);
  all.set(head, first.length);
  all.set(body, first.length + head.length);
  return `b${webCode(all)}`;
}

/** Answer a call of the web library: its arguments and the answer, as FGN-4. */
export async function webRequest(line, { signal, progress } = {}) {
  const parts = line.split(",").map((one) => webBytes(one.slice(1)));
  const [method, url, headers] = parts.map((bytes) => new TextDecoder().decode(bytes));
  const sends = method === "POST" || method === "PUT";
  if (/^ftps?:/i.test(url)) return webReply("A web page can't use ftp; the libreXTalk app and xt can");
  const given = new Headers();
  if (method === "POST") given.set("Content-Type", "application/x-www-form-urlencoded");
  for (const header of headers.split(/\r?\n/)) {
    const colon = header.indexOf(":");
    if (colon < 1) continue;
    try {
      given.set(header.slice(0, colon).trim(), header.slice(colon + 1).trim());
    } catch {
      return webReply(`"${header}" isn't a header a request can have`);
    }
  }
  let response;
  try {
    // As curl does: without the cookies the browser has for other sites.
    response = await fetch(url.trim(), { method, headers: given, body: sends ? parts[3] : undefined, credentials: "same-origin", signal });
    const lines = [`HTTP/1.1 ${response.status} ${response.statusText}`];
    response.headers.forEach((value, name) => lines.push(`${name}: ${value}`));
    const problem = response.ok ? "" : `${response.status} ${response.statusText}`.trim();
    return webReply(problem, lines.join("\n"), await webBody(response, progress));
  } catch {
    return webReply(`${url} isn't reachable, or doesn't let pages read it (CORS)`);
  }
}

/** A response's bytes, telling now and then how many have come. */
async function webBody(response, progress) {
  if (!progress || !response.body) return new Uint8Array(await response.arrayBuffer());
  // Packed on its way, its length isn't that of what comes out.
  const length = response.headers.get("content-encoding") ? null : response.headers.get("content-length");
  const pieces = [];
  let got = 0;
  let told = -Infinity;
  for (const reader = response.body.getReader(); ; ) {
    const { done, value } = await reader.read();
    if (done) break;
    pieces.push(value);
    got += value.length;
    if (performance.now() - told < 100) continue;
    told = performance.now();
    progress(got, length ? Number(length) : null);
  }
  const all = new Uint8Array(got);
  let at = 0;
  for (const piece of pieces) {
    all.set(piece, at);
    at += piece.length;
  }
  return all;
}

/**
 * A request in the background (URL-17): the app's curl, or fetch. The last
 * argument may be a file to send, or to put what comes into (URL-19). One on
 * the disk is curl's own business; the page's store is ours.
 */
export async function webLoad(line, { signal, progress, native, library }) {
  const parts = line.split(",");
  const file = new TextDecoder().decode(webBytes(parts[5].slice(1)));
  const sends = new TextDecoder().decode(webBytes(parts[0].slice(1))) !== "GET";
  const kept = file && !native?.has(file) ? (native?.inStore(file) ?? file) : null;
  try {
    if (kept !== null) {
      parts[5] = "t";
      if (sends) parts[3] = `b${webCode(library.readFile(kept))}`;
    }
    const args = parts.join(",");
    const reply = await (native ? native.webLoad(args, { signal, progress }) : webRequest(args, { signal, progress }));
    if (kept === null || sends || signal.aborted) return reply;
    // "problem", the length of the headers, the headers, and the rest.
    const bytes = webBytes(reply.slice(1));
    const first = bytes.indexOf(10);
    const second = bytes.indexOf(10, first + 1);
    if (first > 0) return reply;
    const start = second + 1 + Number(new TextDecoder().decode(bytes.subarray(first + 1, second)));
    library.writeFile(kept, bytes.slice(start), false);
    return webReply("", new TextDecoder().decode(bytes.subarray(second + 1, start)));
  } catch (e) {
    return webReply(e.message);
  }
}
