// midi.mjs: live MIDI in a web page (MID-1 to MID-8), the page's side of the
// library of ports (crates/xt-midi-ports): the browser's ports, or those of
// the app around the page, which web views don't have. Chrome, Edge, and
// Firefox ask the person first; Safari has no MIDI at all.
//
// What messages mean is the engine's business (stdlib/midi.xt). This only
// carries bytes.

import { after } from "./timer.mjs";

const MOST_MIDI_WAITING = 10000;

const midiCoded = (bytes) => btoa(String.fromCharCode(...bytes));
const midiWire = (text) => `t${btoa(String.fromCharCode(...new TextEncoder().encode(String(text))))}`;
const midiBytes = (code) => Uint8Array.from(atob(code), (c) => c.charCodeAt(0));
const midiText = (one = "t") => new TextDecoder().decode(midiBytes(one.slice(1)));

/** The bytes of a value, as the engine counts them (BIN-3): data is itself,
 *  and text one byte a character, or UTF-8 where that can't be. */
function midiData(one = "t") {
  const bytes = midiBytes(one.slice(1));
  if (one[0] === "b") return bytes;
  const codes = [...midiText(one)].map((c) => c.codePointAt(0));
  return codes.every((c) => c < 256) ? Uint8Array.from(codes) : bytes;
}

/** What brings up each note and pedal that is down, as messages go by. */
function keepDown(down, [status, number, value]) {
  const [kind, channel] = [status & 0xf0, status & 0x0f];
  const key = `${kind === 0xb0 ? "pedal" : "note"} ${channel} ${number}`;
  if (kind === 0x90 && value > 0) down.set(key, Uint8Array.of(0x80 | channel, number, 64));
  else if (kind === 0x90 || kind === 0x80) down.delete(key);
  else if (kind === 0xb0 && number === 64 && value >= 64) down.set(key, Uint8Array.of(status, 64, 0));
  else if (kind === 0xb0 && number === 64) down.delete(key);
}

export class PageMidi {
  #page;
  #native;
  #arrived;
  #access = null;
  #open = new Map();
  #last = 0;
  #error = "";

  /**
   * `arrived` is given an event for the engine, `{target, message, args}`,
   * for each message that comes to a port with a callback (MID-6).
   */
  constructor({ page = globalThis, native = null, arrived = () => {} } = {}) {
    this.#page = page;
    this.#native = native;
    this.#arrived = arrived;
    if (native) native.onMidi = (...news) => this.#tell(...news);
  }

  #tell(target, callback, port, delta, code) {
    // One closed meanwhile has nothing more to say.
    if (this.#open.has(port)) this.#arrived({ target, message: "xtMidiArrived", args: [callback, port, delta, code].map(midiWire).join(",") });
  }

  /** Close every port: the scripts that opened them are gone. */
  stop() {
    for (const number of this.#open.keys()) this.#close(number);
  }

  #close(number) {
    const port = this.#open.get(number);
    this.#open.delete(number);
    if (this.#native) return this.#native.foreign("midiPorts", "xtMidiClose", midiWire(number)).catch(() => {});
    if (!port) return;
    this.#hush(port);
    if (port.listener) port.port.removeEventListener("midimessage", port.listener);
    // Another number may have the same port.
    if (![...this.#open.values()].some((p) => p.port === port.port)) port.port.close();
  }

  async call(name, args) {
    const given = args ? args.split(",") : [];
    const number = Number(midiText(given[0]));
    if (this.#native) {
      if (name === "xtMidiClose") return (await this.#close(number)) ?? midiWire("");
      const answer = await this.#native.foreign("midiPorts", name, args);
      if (name === "xtMidiOpen" && midiText(answer) !== "0") this.#open.set(Number(midiText(answer)), {});
      return answer;
    }
    if (name === "xtMidiError") return midiWire(this.#error);
    this.#error = "";
    try {
      return midiWire(await this.#answer(name, given, number));
    } catch (e) {
      // MID-3: a failure is an outcome, which midiLastError tells.
      this.#error = e?.message || String(e);
      return midiWire({ xtMidiOpen: 0, xtMidiSend: false }[name] ?? "");
    }
  }

  /** The browser's ports. It asks the person the first time. */
  async #ports(kind) {
    const navigator = this.#page.navigator;
    if (!navigator?.requestMIDIAccess) throw new Error("This browser has no MIDI ports");
    // With SysEx if the person allows that too.
    this.#access ??= await navigator
      .requestMIDIAccess({ sysex: true })
      .catch(() => navigator.requestMIDIAccess())
      .catch(() => {
        throw new Error("MIDI isn't allowed here");
      });
    return [...(kind === "in" ? this.#access.inputs : this.#access.outputs).values()];
  }

  #find(number, type) {
    const port = this.#open.get(number);
    if (!port) throw new Error(`There is no open MIDI port ${number}`);
    if (port.port.type !== type) throw new Error(`That MIDI port is an ${port.port.type}`);
    return port;
  }

  async #answer(name, given, number) {
    const text = (n) => midiText(given[n]);
    switch (name) {
      case "xtMidiPorts":
        return (await this.#ports(text(0))).map((p) => p.name ?? "").join("\n");
      case "xtMidiOpen":
        return this.#openPort(text(0), text(1), text(2), text(3));
      case "xtMidiSend":
        this.#find(number, "output").port.send(midiData(given[1]));
        return true;
      case "xtMidiWaiting":
        return this.#find(number, "input")
          .waiting.splice(0)
          .map(([delta, bytes]) => `${delta} ${midiCoded(bytes)}`)
          .join("\n");
      case "xtMidiRecord":
        // The clock of the events' own time stamps.
        this.#find(number, "input").take = { started: this.#page.performance.now(), events: [] };
        return "";
      case "xtMidiRecorded": {
        const port = this.#find(number, "input");
        const { take } = port;
        if (!take) throw new Error("Nothing is being recorded from that MIDI port");
        port.take = null;
        return take.events.map(([time, bytes]) => `${time} ${midiCoded(bytes)}`).join("\n");
      }
      case "xtMidiPlay":
        this.#play(number, this.#find(number, "output"), text(1), text(2), text(3));
        return "";
      case "xtMidiStop":
        this.#hush(this.#find(number, "output"));
        return "";
      case "xtMidiPlaying":
        return !!this.#open.get(number)?.playing;
      case "xtMidiIgnore": {
        const port = this.#find(number, "input");
        [port.sysex, port.time, port.sensing] = [1, 2, 3].map((n) => text(n) === "true");
        return "";
      }
      case "xtMidiClose":
        this.#close(number);
        return "";
      default:
        throw new Error(`${name} isn't a MIDI function`);
    }
  }

  /**
   * Play a take (MID-14): lines of milliseconds and a message in base64. The
   * browser sends each at its exact moment if it has it a little before, so
   * every 50 ms it gets those of the next 200.
   */
  #play(number, port, take, target, callback) {
    this.#hush(port);
    const events = take ? take.split("\n").map((line) => [Number(line.split(" ")[0]), midiBytes(line.split(" ")[1])]) : [];
    const now = () => this.#page.performance.now();
    const playing = (port.playing = { started: now(), down: new Map(), last: 0, cancel: null });
    let next = 0;
    const step = () => {
      for (; next < events.length && playing.started + events[next][0] < now() + 200; next++) {
        const [time, bytes] = events[next];
        playing.last = playing.started + time;
        port.port.send(bytes, playing.last);
        keepDown(playing.down, bytes);
      }
      const left = playing.last - now();
      if (next < events.length || left > 0) {
        playing.cancel = after(next < events.length ? 50 : left, step);
        return;
      }
      port.playing = null;
      if (callback) this.#tell(target, callback, number, 0, "");
    };
    step();
  }

  /** Stop what plays to a port, and bring up the notes it left down, after
   *  those the browser has already been given. */
  #hush(port) {
    const { playing } = port;
    if (!playing) return;
    port.playing = null;
    playing.cancel?.();
    const at = Math.max(this.#page.performance.now(), playing.last);
    for (const bytes of playing.down.values()) port.port.send(bytes, at);
  }

  async #openPort(kind, which, target, callback) {
    if (kind.startsWith("virtual")) throw new Error("A web page can't make virtual MIDI ports");
    const ports = await this.#ports(kind);
    const found = /^\s*\d+\s*$/.test(which) ? ports[Number(which)] : ports.find((p) => p.name?.toLowerCase() === which.toLowerCase());
    if (!found) throw new Error(/^\s*\d+\s*$/.test(which) ? `There is no MIDI port ${which.trim()}` : `There is no MIDI port "${which}"`);
    await found.open();
    const number = ++this.#last;
    // MID-7: all ignored until a script asks for them.
    const port = { port: found, waiting: [], sysex: true, time: true, sensing: true, before: null };
    if (kind === "in") {
      port.listener = (event) => this.#came(number, port, event, target, callback);
      found.addEventListener("midimessage", port.listener);
    }
    this.#open.set(number, port);
    return number;
  }

  #came(number, port, { data, timeStamp }, target, callback) {
    const first = data[0];
    if ((first === 0xf0 && port.sysex) || ((first === 0xf1 || first === 0xf8) && port.time) || (first === 0xfe && port.sensing)) return;
    const delta = Math.max(0, (timeStamp - (port.before ?? timeStamp)) / 1000);
    port.before = timeStamp;
    // MID-11: a take has all of them, wherever else they go.
    if (port.take) port.take.events.push([Math.max(0, Math.round((timeStamp - port.take.started) * 1000) / 1000), data]);
    if (callback) return this.#tell(target, callback, number, delta, midiCoded(data));
    if (port.waiting.length >= MOST_MIDI_WAITING) port.waiting.shift();
    port.waiting.push([delta, data]);
  }
}
