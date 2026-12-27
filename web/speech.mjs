// speech.mjs: text to speech with the browser's own voices (TTS-1 to TTS-3),
// the page's side of the speech library (crates/xt-speech). The browser
// usually offers the system's voices. In a native app whose web view can't
// speak, host.mjs asks the app instead.

/** A value as the engine reads it (FGN-4): `t` and its UTF-8 in base64. */
function speechWire(text) {
  return `t${btoa(String.fromCharCode(...new TextEncoder().encode(text)))}`;
}

/** The arguments of a call, as text. */
function speechArguments(line) {
  const text = (code) => new TextDecoder().decode(Uint8Array.from(atob(code), (c) => c.charCodeAt(0)));
  return line ? line.split(",").map((one) => text(one.slice(1))) : [];
}

/** Names that tell a voice's gender, which browsers don't. */
const SPEECH_GENDERS = {
  female: /\b(female|woman|samantha|victoria|karen|moira|tessa|kathy|vicki|allison|ava|susan|fiona|kate|serena|flo|sandy|shelley|zira|hazel|aria|jenny|sonia)\b/i,
  male: /\b(male|man|alex|daniel|fred|tom|bruce|ralph|junior|oliver|rishi|eddy|reed|rocko|albert|aaron|david|mark|george|guy|ryan)\b/i,
};

export class PageSpeech {
  #synth;
  #Utterance;
  #voice = null;
  #speed = null;
  #pitch = null;
  #volume = 100;

  /** The page's speech, or null where the browser has none. */
  static find(page) {
    const { speechSynthesis: synth, SpeechSynthesisUtterance: Utterance } = page ?? {};
    return synth && Utterance ? new PageSpeech(synth, Utterance) : null;
  }

  /** The answer where nothing can speak: `the result` says so (TTS-1). */
  static none(name) {
    const quiet = { isSpeaking: "false", speechVoices: "", getSpeechVolume: "100", stopSpeech: "", unloadSpeech: "" };
    return speechWire(quiet[name] ?? "Text to speech isn't available in this browser");
  }

  constructor(synth, Utterance) {
    this.#synth = synth;
    this.#Utterance = Utterance;
  }

  /** Answer a call: its name and arguments, and the answer, as FGN-4. */
  async call(name, line) {
    return speechWire(String((await this.#do(name, speechArguments(line))) ?? ""));
  }

  async #do(name, args) {
    const number = (low, high) => {
      const n = args[0]?.trim() ? Number(args[0]) : NaN;
      if (!Number.isFinite(n)) throw new Error(`${name}: "${args[0] ?? ""}" is not a number`);
      return Math.min(high, Math.max(low, n));
    };
    switch (name) {
      case "speak":
        return this.#speak(...args);
      case "stopSpeech":
      case "unloadSpeech":
        return void this.#synth.cancel();
      case "isSpeaking":
        return this.#synth.speaking || this.#synth.pending;
      case "speechVoices": {
        const gender = (args[0] ?? "").trim().toLowerCase();
        const voices = (await this.#voices()).filter((v) => !gender || this.#gender(v) === gender);
        return [...new Set(voices.map((v) => v.name))].join("\n");
      }
      // An unknown name goes back to the system's voice.
      case "setSpeechVoice":
        this.#synth.cancel();
        this.#voice = await this.#named(args[0] ?? "");
        return;
      case "setSpeechSpeed":
        this.#speed = number(1, 300);
        return;
      case "setSpeechPitch":
        this.#pitch = number(30, 127);
        return;
      case "setSpeechVolume":
        this.#volume = number(0, 100);
        return;
      case "getSpeechVolume":
        return Math.round(this.#volume);
      default:
        throw new Error(`${name} isn't a speech function`);
    }
  }

  async #speak(text = "", voice = "", gender = "") {
    // One speech at a time: a new one stops the last.
    this.#synth.cancel();
    if (!text.trim()) return;
    const saying = new this.#Utterance(text);
    let chosen = this.#voice;
    if (voice.trim()) chosen = await this.#named(voice);
    if (gender) chosen = (await this.#voices()).find((v) => this.#gender(v) === gender) ?? null;
    if (chosen) {
      saying.voice = chosen;
      saying.lang = chosen.lang;
    }
    // About 180 words a minute is a browser's usual speed. The pitch is half
    // to twice as high, 60 being as usual.
    if (this.#speed !== null) saying.rate = Math.min(10, Math.max(0.1, this.#speed / 180));
    if (this.#pitch !== null) saying.pitch = Math.min(2, 2 ** ((this.#pitch - 60) / 24));
    saying.volume = this.#volume / 100;
    this.#synth.speak(saying);
  }

  /** The voices; some browsers have them only a moment after the page asks. */
  async #voices() {
    const now = this.#synth.getVoices();
    if (now.length > 0 || !this.#synth.addEventListener) return now;
    await new Promise((done) => {
      this.#synth.addEventListener("voiceschanged", done, { once: true });
      setTimeout(done, 1000);
    });
    return this.#synth.getVoices();
  }

  #gender(voice) {
    // `female` first: it has `male` in it.
    return Object.keys(SPEECH_GENDERS).find((g) => SPEECH_GENDERS[g].test(voice.name)) ?? "";
  }

  async #named(name) {
    const wanted = name.trim().toLowerCase();
    const voices = await this.#voices();
    return (
      voices.find((v) => v.name.toLowerCase() === wanted) ??
      voices.find((v) => wanted && v.name.toLowerCase().startsWith(`${wanted} (`)) ??
      null
    );
  }
}
