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
export async function webRequest(line) {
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
    response = await fetch(url.trim(), { method, headers: given, body: sends ? parts[3] : undefined, credentials: "same-origin" });
    const lines = [`HTTP/1.1 ${response.status} ${response.statusText}`];
    response.headers.forEach((value, name) => lines.push(`${name}: ${value}`));
    const problem = response.ok ? "" : `${response.status} ${response.statusText}`.trim();
    return webReply(problem, lines.join("\n"), new Uint8Array(await response.arrayBuffer()));
  } catch {
    return webReply(`${url} isn't reachable, or doesn't let pages read it (CORS)`);
  }
}
