## 5. Architecture (continued)

### 5.19 The `player` and `browser` parts (first step built)

**Built (2026-11-29), PRT-11:** both are standard kinds defined in `stdlib/parts.xt` (`part player extends part`, `part browser extends part`), registered at startup like a script's kinds (`stdlib::scripted_parts`).
Player: `filename` (every object's), `paused` (default true), `looping`, `showController`, `playLoudness`, `playRate`, `currentTime`; `start player`/`stop player` set `paused` and send `playStarted`/`playStopped`; the page's controls send `playStarted`, `playPaused`, and `playStopped` at the end.
Browser: `url`, `htmlText`; `browserDocumentLoadComplete <url>` after a load; `do <js> as javascript in browser <b>` goes to `Host::run_javascript_in` (no user level: it reaches only that sandbox) and works for pages given by `htmlText`, which the page prefixes with a small `postMessage` receiver (`RECEIVER`, `runInBrowserPart`); other pages time out with a clear error.
In the page both live in a layer beside the screen (`syncEmbeds`): kept between redraws (a video plays on, a page keeps its state), placed over their placeholders, stacked between windows (explicit z-index per window), hidden during visual effects and placed again after, and cut off at the card's edges like every part (2026-12-03).
The view gives a scripted instance's kind as `part`.
**Built (2026-11-29), PLY-1:**
`duration` (reported by the page on `loadedmetadata`), `currentTime` reported where playing pauses or ends, and `the callbacks` (lines of `seconds,message`, sent as playing passes each time; Provisional, LiveCode uses timeScale units).
Browsers play only after the person has used the page: a refused `play()` sets `paused` back to true.
Not for the web page: `go back`/`go forward` and other sites' titles (a page may not steer or read another site's frame).
Not yet: start and end times, network permission for `url`, native backends.
**What plays a player (PLY-2, maintainer, 2026-12-22):** once native toolkit parts are built, a player in a native build is backed by the system's own media API: AVFoundation on macOS, Media Foundation on Windows, and on Linux and the BSDs whatever is installed (GStreamer, VLC's libvlc, or the like, found at run time, never bundled); until then, and in the web page, it is backed by the web view's HTML5 media elements (`<video>`, `<audio>`), in native apps too.
  The backend says what it can't do (as native parts may draw fewer properties), and scripts see the same properties and messages whichever plays.
**Gaps against OpenXTalk's player (PLY-3, planned, from OXT-Beyond's dictionary 2026-12-22):**
  - Built since: `mediaTypes` and `trackCount` (PLY-7, 2026-12-22): `video` and `audio` by commas, and how many kinds, as far as the browser tells (Safari and Firefox list audio tracks; Chrome counts decoded sound, so it tells of a video's sound once some has played; a file with no picture is sound).
  - Words from other dialects for movies and playing (maintainer, 2026-12-22: take any that fit): to gather from documentation and add to `docs/syntax-origins.md` first, then build where they don't clash with OXT; LiveCode's `play videoClip` and `prepare`, SuperCard's and Oracle Media Objects' movie words, and HyperCard's QuickTime tools are the places to look.
**Streams (PLY-8, maintainer, 2026-12-22):** a live stream has no length, so its `duration` is empty; the controller's scrubber spans the part the browser still holds (its seekable range), so what has played can be gone back to, up to the live edge; a LIVE button at its right goes to the edge and is red while playing there; `loadedTime` is the end of the held part; the step buttons stay inside it, and the selection isn't shown.
**Other dialects' movie words (PLY-10 to PLY-12, 2026-12-22, from OXT-Beyond's Dictionary):** PLY-10: `mirrored` (LiveCode 6.7) flips a player's picture left to right. PLY-11: `showBadge` (MetaCard, LiveCode 1.0): with `showController` false, a small badge at the bottom left; clicking it sets `showController` to true. PLY-12: `the movie` (synonym `the movies`) is the videoClip `play` is playing, or `done`; a sound from an audioClip or a file isn't a movie. The rest are listed in `docs/syntax-origins.md`: `play pause`, `resume`, and `step` are planned with videoClips shown as pictures; QuickTime VR, tracks, and QuickTime-only words are not planned.
**Video sites (PLY-9, built 2026-12-22, maintainer: a kind that extends player):** `webVideo` (`part webVideo plural webVideos extends player`) has every property and message of a player; its `filename` is the address of a YouTube, Vimeo, or Dailymotion video page (`watch?v=`, `youtu.be`, `embed`, `shorts`, `live`; `vimeo.com/<id>` with a private link's hash; `dailymotion.com/video/<id>`, `dai.ly`), and the page shows that site's own embedded player in a frame: YouTube's privacy-enhanced youtube-nocookie.com player with `enablejsapi`, `player.vimeo.com/video/<id>`, and Dailymotion's `embed/video/<id>?api=postMessage`.
  The site's controls replace ours (their terms keep their controls and branding), and the media is never taken out of the site's player, which their terms forbid; no download tools.
  The page drives it by messages to the frame as each site's embedding interface documents them, with no script of theirs in our page: play, pause, seek, volume, and rate (not Dailymotion); back come ready, playing, paused, ended, the time played, and the length, read as a player's: `playStarted`, `playPaused`, `playStopped`, `duration`, `currentTime` where it paused or stopped, `callbacks`, and `looping` (it starts again at the end); messages are taken only from the frame and the site's own origin.
  It is network access, so the frame loads only at user level 6, as `url`'s web addresses (URL-3); below that it shows a note; an address none of the sites has sends `playerError` "not a video site's page".
  Tests stay offline: the address reading, the messages, and the commands are unit tests; a browser test checks the frame's address in a Chrome that resolves no host names; talking to the real sites hasn't been tried (needs the maintainer's approval to use the network).
  Not yet: the selection, `loadedTime`, `mediaTypes`, and more sites.
**`prepare videoClip` (PLY-6, 2026-12-22, from OXT-Beyond's dictionary):** `prepare videoClip <clip or path> [looping] [at h,v]`, as `play` takes it; media streams as it plays, so it only finds the clip or file, and the result says `invalid URL: ...` when neither is there.
**Times in timeScale units (PLY-4, maintainer, 2026-12-22: follow OXT):** `currentTime`, `duration`, `loadedTime`, `startTime`, `endTime`, and `callbacks` are counted in the player's `timeScale` (intervals a second): 1000 for HTML5 media, the media's own on native backends; they were seconds before. `playSelection` plays only from `startTime` to `endTime`; `showSelection` shows the selection in the controller.
The controller changes a button's icon only when it differs (2026-12-26): replaced on every frame, a press on the icon itself was no click, so Pause seldom worked.
The page sets a player's `paused` only when the engine's value changes (2026-12-26): a redraw between the person's click and the browser's `play` event still had the old one, and the player flipped between the two without end.
**Media kept in a stack (MED-1, MED-2, maintainer 2026-12-24: the IDE imports sounds, movies, and pictures, embedded or by reference, compatible with MetaCard's and OXT's syntax and formats):**
  MED-1: `import audioClip from file <path>` (MetaCard, OXT) makes an audioClip named after the file, its `text` the sound file, and puts its long id in `it`; WAV, MP3, Ogg, FLAC, MP4 (M4A), and MIDI are kept as they are; AIFF (and AIFF-C's uncompressed forms) and AU (8- to 32-bit samples, mu-law, A-law) become WAV with the same samples, as only Safari plays them (`sound_file.rs`, from the formats' published descriptions); a compressed AIFF-C is kept as it is, with a warning; a movie is an error.
  MED-2: `import videoClip from file <path>` keeps a movie file as it is: MP4 and MOV, WebM and Matroska, AVI, MPEG; AVI and MPEG-1 play in no browser, so they are kept with a warning; a sound or another file is an error.
  MED-5 (maintainer, 2026-12-27: "an image or Clips should have a FilePath or URL for when it's linked and not embedded into the stack"): an audioClip or videoClip with no `text` plays the file or web address in its `filename`, read each time with that one's permission; AIFF and AU are played as WAV; one linked isn't saved in OXT's format, and a note says so.
  MED-6 (maintainer, 2026-12-27): an image or a clip is linked or embedded, never both: setting a filename drops the embedded data ("maybe clearing it would be better"), and embedding, painting too, drops the filename; an emptied one leaves the other; a stack being opened keeps both, and an image that has both shows the embedded picture.
  MED-7 (maintainer, 2026-12-30): `embed <object>` reads the file or web address an image or a clip is linked to into the stack, with import's checks, and drops the link; one embedded already is left alone; `embed <object> from file <path>` takes any file in place of what is there.
  `embed <object>` is a plain handler of the standard library (`media.xt`), so a script's own `embed` still works; only the `from file` forms are syntax.
  MED-8 (maintainer, 2026-12-30: "reference" rather than "link", and "from file" rather than "to file"): `reference <object> from file <path>` links to a file that is there; it is read and checked first, never written, and only then is what was embedded dropped.
  Setting the `filename` stays the unchecked way, for a web address an image can show but a page can't read.
  Players don't join in, as their media is never kept in the stack.
  MED-9 (2026-12-30): the page finds an image's linked file as a player's (`mediaUrl`): a file a script wrote or the person picked, a file on the disk by its full path in a native app, else an address beside the page; before, only the last worked for images.
  MED-10 (maintainer, 2026-12-31): a relative `filename` of an image, a clip, or a player is looked for from the default folder, then from the folder its stack is saved in, as OpenXTalk's dictionary says ("from the defaultFolder or the folder the stack is saved in"); before, a native app found neither.
  The engine puts the full paths in the view (`filePaths`), and the page shows the first that is there (`linkedUrl` in `web/native.mjs`); `play` reads a clip's file from the first of them that can be read, and `embed` and `reference` look in the same places.
  MED-4 (2026-12-25): an MP4 or MOV file is a sound (`m4a`) when its main brand is `M4A ` or `M4B `, or when it has a sound track and no picture track; so an audioClip takes it and a videoClip refuses it (before, every one counted as a movie, and `.m4a` files were refused for audioClips).
  MED-3 (2026-12-24, asked by the maintainer: keep an imported sound's tuning rather than only its samples): a sound's base note (the MIDI note its samples sound at when played at their rate) and its loops are kept in the WAV file's `smpl` chunk (the RIFF sampler chunk), from an AIFF file's INST and MARK chunks or a Mac `snd` header (MHC-29); a loop of one frame or none isn't kept. `play` with notes uses them on an audioClip's samples (SND-9).
  The page plays clips through Blob object URLs (`web/ui.mjs`), so no `data:` URL limit applies; the engine has no size cap; the IDE's import warns above 16 MB a file and offers a reference instead (maintainer, 2026-12-24).
  OXT keeps an audioClip as raw samples (format, channels, width, rate; OXT-17), not a file, so saving clips in OXT's format turns WAV back into samples (OXT-24), and an MP3 or Ogg clip has no OXT form.
**The controller (PLY-5, maintainer, 2026-12-22: on a par with QuickTime's and OXT's):** the page draws its own, the same in every browser, under the media: sound (a click mutes), play and pause, the scrubber (what has loaded, the selection, the playhead to drag, sending `currentTimeChanged`; Shift-drag selects when `showSelection` is true, setting `startTime` and `endTime` and sending `selectionChanged`), a step back and forward (a thirtieth of a second, as browsers don't give a video's frame rate). `showController` false hides it.
**The controller's look (PLY-13, maintainer, 2026-12-24: "more modern", as OS X Tiger's scrubber bar rather than the Platinum one):** a light glossy bar, buttons with no lines between them, a rounded groove for the time with the loaded part and the selection inside it, and a round knob for the playhead, drawn in CSS with none of Apple's pictures.
  Each color is a CSS variable on the player (`--xt-player-bar-top`, `--xt-player-groove`, `--xt-player-chosen`, `--xt-player-knob-edge`, and the rest in `screen.css`), so a later step can let a stack or a theme change them (maintainer: elements to be user-modifiable later); the bar stays 16 pixels high, and the place to press is wider than the groove.

Both are ordinary parts (5.13): a rect, visibility, a script, the message path of a control, and a presentation role a toolkit backend fills.
Headless, they keep their properties and do nothing else.
Property and message names below are proposals, written to match what OpenXTalk scripts expect where we know it; **check them against OXT's documentation before building** (docs only, section 4).

**`player`: a media playback controller** (presentation role `MediaPlayer`)

- Properties: `filename` (a path or URL to play; the media is not stored in the stack, matching OXT), `currentTime`, `duration` (read-only), `startTime` and `endTime` (the part to play), `playRate`, `looping`, `playLoudness`, `showController` (show the backend's controls), and `callbacks` (times at which to send messages).
  The OXT format stores exactly a player's filename, start and end time, play rate, and callbacks (format PDF, "Player"), so those round-trip on import and export.
- Commands and messages: `start player "x"`, `stop player "x"`; messages such as `playStarted`, `playStopped`, `playPaused`, and the callback messages.
- Backends: the HTML5 backend uses `<video>`/`<audio>`; native backends use the platform's media framework (AVFoundation, Media Foundation, GStreamer through a permissive binding). **ffmpeg is not bundled** (section 4).
- Open: how a player relates to `videoClip` and `audioClip` (play a stored clip in a player?); time units (milliseconds, or a `timeScale` as in OXT); what a headless host reports for `duration`.

**`browser`: a web page in its own context** (presentation role `WebView`)

- Properties: `url` (load this page; setting it navigates), `htmlText` (set it to show HTML given directly; reading it gives the current page's HTML where the backend can, see the limits below), plus proposals to check: `title` and `canGoBack`/`canGoForward` (read-only), `userAgent`, `scrollbars`, `allowNewWindows`, and `javaScriptHandlers` (the names of xTalk handlers the page may call).
  `htmlText` here is a property of this kind only; it is unrelated to a field's styled text.
- Commands and messages: `go back`/`go forward`/`reload` in a browser, `do <js> as javascript in control "x"` to run JavaScript in the page (see "JavaScript" below), and messages such as `browserNavigateBegin`, `browserNavigateComplete`, `browserDocumentLoadComplete`, and `browserNavigateFailed`.
- **Its own context (security):** the page runs in a separate, sandboxed document.
  It never shares the stack's scripts, variables, or objects.
  It can reach xTalk only through the handlers named in `javaScriptHandlers`, and the stack reaches it only through `do ... in browser` and its properties.
  Loading a URL is network access, so it goes through the same permission layer as `url` (5.13).
  A page set through `htmlText` gets a unique origin, never the stack's.
  **PRT-15 (2026-12-11):** a link to a place in such a page (`#name`) scrolls there; left to the browser it would load the surrounding page's address, as a page given as text has none of its own, and leave the part blank.
- Backends: the HTML5 backend uses a sandboxed `<iframe>` (`srcdoc` for `htmlText`, `src` for `url`, `sandbox` to keep it separate, `postMessage` for the bridge); native backends use the system web view (WKWebView on macOS and iOS, WebView2 on Windows, WebKitGTK on Linux).
  Embedding a whole browser engine (for example CEF) is possible but heavy; check licenses first.
- **Browser limits:** a page from another site cannot be read from the hosting page (the same-origin rule), so in the HTML5 backend `htmlText` of a remote page reads as empty unless that site's CORS headers let the host fetch it, and `do ... as javascript in control` works for pages given through `htmlText`, from the same site, or from another site that allows it (see "JavaScript" above).
  Many sites refuse to be framed at all.
  Native web views do not have these limits.
  The headless host keeps `url` and `htmlText` as plain properties and loads nothing.
- **Built (2026-11-29), JS-1:**
  `do <code> as javascript` (also `as js`) asks `Host::run_javascript`, which may answer later; the value of the code's last expression goes in `the result` (as LiveCode does for other languages; a promise is awaited; nothing is empty; objects and arrays become JSON text), and a JavaScript error is an xTalk error `try` catches.
  It needs user level 6 (`Capability::JavaScript`, the default) and a host that has JavaScript: the web page runs it with an indirect `eval` in its own global scope (WebAssembly request `javascript`, reply `xt_reply_script`); the default host and `xt` say "JavaScript isn't available here".
  `do ... as javascript in <object>` is parsed and is an error until browser parts exist.
  Our shell `do` still puts output in `it`; reconciling the two is open.
- **JavaScript (maintainer's direction, 2026-11-28), as in OpenXTalk Community:**
  - `do tJS as javascript` runs JavaScript **in the page the stack itself is running in**, when the stack runs in a browser (the browser host). It is one more language for `do ... as` (R6), next to the shells.
  - `do tJS as javascript in control tMyBrowser` runs it **inside that browser part's own context** instead: its page, not the stack's.
    `control` is the generic `part` synonym (5.13), so `in widget "x"`, `in part "x"`, and `in browser "x"` mean the same; the object must be a `browser` part, or it is an error.
  - Both run through the `Host` and may finish later (HST-1 to HST-3), because JavaScript in a browser is asynchronous: a promise is awaited before the script goes on.
    The JavaScript's value comes back as text (a value that is not text is turned into JSON text, or into an array once arrays have syntax); a JavaScript error is an xTalk runtime error that `try` can catch.
    Proposed: the value goes in `the result`, as LiveCode does for `do ... as` other languages; check this against OXT's documentation (our shell `do` puts output in `it` and the exit status in `the result`, so the two should be reconciled before building).
  - Where it is available: `do ... as javascript` works when the host offers JavaScript: the browser host (and the HTML5 backend for `in control`), later native hosts through an embedded engine such as QuickJS (section 11) or a native web view for `in control`.
    Elsewhere it is a clear error ("JavaScript isn't available here"), and `the platform` (5.14) lets a script check first.
  - Permission: JavaScript in the hosting page can reach the whole page (its storage, its DOM), so it is gated like shell access: a host allows it or not.
    A stack opened from somewhere else into an IDE page must not run JavaScript there without the person's permission.
    JavaScript in a `browser` part only reaches that part's sandboxed page.
  - Inside a browser part, the HTML5 backend runs the code through `postMessage` to a small receiver in the part's page.
    That works for pages given through `htmlText`, pages from the same site, **and pages from another site when that site allows it** (maintainer, 2026-11-28), in one of two ways: (a) the other site's page includes the receiver and accepts messages from our page (the usual opt-in for embedded content; CORS does not apply here, and no browser lets a page run code inside a framed page from another site without such cooperation); or (b) the other site's CORS headers allow our page to `fetch` its HTML, which the host then shows through `htmlText`, so the JavaScript runs, but in our sandboxed context rather than as that site, so its cookies and its own same-site requests behave differently.
    Native web views run code directly (`evaluateJavaScript` and the like) and have none of these limits.
- Stack files: the `.xtstack.html` form stores `url` and `htmlText` as properties (the HTML text is escaped like any value).
  OXT import: a widget of kind `com.livecode.widget.browser` (the name to verify) maps to a `browser` part, its saved state to properties; anything unmapped goes in the loss report (5.12).
- Open: the exact property and message names; whether `htmlText` reads back the live page or only what was set; how the bridge passes values (text only, or arrays later); per-browser-part permissions (which sites may load).
**The piano (PNO-1 to PNO-11, built 2026-12-23, maintainer: port the Piano Widget to the part system):** `piano` (`part piano plural pianos kind "org.openxtalk.widget.pianowidget" extends part`) is the maintainer's own Piano Widget (by Paul McClernan, with suggestions from Bernd Niggemann), ported from its source with the author's permission; design and rules in `docs/design/piano.md`.
  Every property and message is the widget's (`lowOctave`, `highOctave`, `hilitedNotes`, `colorNotes`, `chordFormula`, `chordPreset`, `lockToScale`, `lockToTonicWithScale`, the colors, `noteOn` and `noteOff` with item lists of numbers and names); the logic is xTalk in the definition.
  The page draws the keys as one SVG and tells the engine `xtPianoPress <key>` and `xtPianoRelease` only when the key under the pointer changes (PNO-9, PNO-10); a Piano Widget from an OpenXTalk stack opens as a piano with what it saved (PNO-11).
  `play piano c4` is still the voice. It makes no sound of its own; the Tour's Music card plays its notes with `play`.

### 5.20 Data formats: JSON, XML, zip, base64, styled text (planned, design in progress)

The maintainer's list of core data formats besides text, and drop-in replacements for the OpenXTalk externals that provide them today, so scripts move between xTalks unchanged.
**Clean room:** revZip and revXML are part of LiveCode's GPL engine and externals, so match their documented commands and functions from the documentation only. mergJSON's license must be checked before using anything beyond its documentation.
Names and signatures below are to be checked against OXT's documentation before building.

**JSON (built 2026-11-28, `json.rs`, rules JSN-1 to JSN-6; `the properties of`, PRP-2)**

- Functions, as in OXT Community: `JSONToArray(tJSON)` and `ArrayToJSON(tArray)`, plus the optional arguments OXT has (check the docs, for example a forced root type and a pretty-print flag).
- Property-like forms: `the JSON of tArray`, `the minified JSON of tArray` (no spaces or line breaks), `the prettified JSON of tArray` (indented, one entry per line). `the JSON of` is the minified form unless the docs say otherwise.
- **Objects as data:** `the JSON of the properties of button 1` and `the prettified JSON of tPartRef`. This needs `the properties of <part>` (an array of its properties, also settable, as in LiveCode), which is a small object-model step of its own.
- Mapping, proposed: an array whose keys are exactly 1 to n becomes a JSON array, and any other array a JSON object (in our natural key order, so output is deterministic).
  Text that is a valid JSON number becomes a number, `true` and `false` become booleans, and everything else becomes a string.
  When reading, objects and arrays become arrays (JSON arrays with keys 1 to n), numbers keep their exact digits as text, booleans become `true`/`false`, and `null` becomes empty.
  Bad JSON is an error that `try` catches, with the position.
- Where it lives: a native module with no dependencies, in the core for now (`json.rs`), moving into the standard library layer (5.3) when that exists.
- **As built:**
  `JSONToArray(tJSON)`; `ArrayToJSON(tValue [, forceRootType [, pretty]])` with `forceRootType` `object`, `array`, or empty, and `pretty` `true` or `false` (minified by default; the argument order is as remembered from OXT's JSON library, to check); `the JSON of x` and `the minified JSON of x` (the same), `the prettified JSON of x` (also `the pretty JSON of x`): two spaces of indent, one entry per line.
  The mapping is the proposed one above; empty arrays write as `{}` unless forced to `[]`.
  A script's own handler named `JSONToArray` or `ArrayToJSON` overrides the built-in.
  Bad JSON is an error with its line and column; nesting deeper than 500 is refused.
  **Keys ignore case** (VAL-11), so `{"a": 1, "A": 2}` reads as one entry, the last; this is a real difference from JSON, to keep in mind for the case-sensitivity decision.
- **`the properties of <part>`** (PRP-2): an array of the part's stored properties (custom ones included) and its `id`, without the script, as in LiveCode.
  `set the properties of <part> to tArray` sets each one, skipping `id` (and setting `script` through the script compiler if present), so the array from one part can be set onto another.
  So `the JSON of the properties of button "OK"` and `the prettified JSON of the properties of button 1` work.

**A binary data value (built 2026-11-29, BIN-1 to BIN-7; was the proposal below)**

- **Built:**
  `Value::Data` holds bytes (BIN-1).
  Used as text, each byte is one character 0 to 255 (Latin-1), as LiveCode treats binary strings, made once and kept (BIN-2); so `the length` counts bytes and every text function works on data without loss.
  Text used as bytes is one byte per character when every character is 0 to 255, else UTF-8, so data that became text becomes the same data again (BIN-3).
  BIN-12 (2026-12-25): data joined to data with `&` stays data; put after or into a chunk, it becomes text.
  `byte` chunks: a byte is a character in such text (read, write, delete, `repeat for each byte`); in wider text, the UTF-8 bytes are read and counted and writing one is an error (BIN-4).
  `base64Encode` (lines of 76) and `base64Decode` (white space skipped, other bad characters an error) (BIN-5); `textEncode`/`textDecode` with UTF-8 (default), UTF-16 (LE; also LE and BE), ISO-8859-1 (also `native`) (BIN-6), and UTF-32 (LE, as OXT-Beyond 9.7.1 writes it on a Mac; also LE and BE; a value past U+10FFFF or a surrogate decodes as U+FFFD) (UNI-1, 2026-12-11); `textDecode` keeps a byte order mark as U+FEFF, as OXT-Beyond does; `open file` with no encoding named, and `url "file:"`, read a byte order mark (UTF-8, UTF-16LE/BE, UTF-32LE/BE; UTF-32LE before UTF-16LE, whose mark begins the same way), take its encoding, and leave it out (UNI-2, 2026-12-11: OXT-Beyond's dictionary for `open file`; observed there, `url "file:"` leaves the mark out but `open file` keeps it as a character, and libreXTalk follows the dictionary); a later read or write of that open file goes on in that encoding; `numToByte` (low 8 bits) and `byteToNum` (BIN-7).
  **Single-byte sets (UNI-3 to UNI-9, built 2026-12-23, maintainer: "yes build the MacRoman functions"; observed in OXT-Beyond on macOS the same day).** `crates/xt-core/src/charsets.rs` holds the one MacRoman table, which the engine and the HyperCard and OXT stack readers share (ported from HC, MIT, `crates/xt-core/LICENSE-HC`), and a CP1252 table; every byte reads and writes back the same in MacRoman, CP1252, and ISO-8859-1.
  `textDecode`/`textEncode` also take `MacRoman` (0xDB is €, 0xF0 Apple's logo U+F8FF), `CP1252`, `Native`, and `ASCII`; `macintosh`, `Mac`, and `x-mac-roman` stay errors, as in OXT-Beyond (UNI-3).
  A character MacRoman, CP1252, Native, or ASCII lacks is written as `?` (UNI-4); ISO-8859-1 still makes it an error.
  `Native` follows `the platform` (fixed when the engine is built, PLT-1): MacRoman on macOS and iOS, as OXT-Beyond on a Mac; CP1252 on Windows and ISO-8859-1 elsewhere, the web page included, as OXT's dictionary describes those platforms (UNI-5).
  `ASCII` reads as `Native` and writes `?` past 127, an OXT quirk (UNI-6).
  `macToISO` reads each character 0 to 255 as a MacRoman byte and gives the character it means; `isoToMac` gives each character's MacRoman byte, `?` when it lacks one; together they round-trip all 256 bytes (UNI-7).
  `numToNativeChar` and `nativeCharToNum` use the native set; 63 for a character it lacks (UNI-8).
  `uniEncode`/`uniDecode`, deprecated in OXT, between single-byte text and little-endian UTF-16, with the languages English/ANSI, Roman, UTF8, and Unicode/w; the others are an error (UNI-9).
  **Not changed:** `url "file:"` and `open file` with no encoding read UTF-8, not the native set; what OXT-Beyond does with such bytes in a text file is not yet checked (the run was blocked, 2026-12-23); today a classic Mac text file needs `open file f for "MacRoman" text read` or `textDecode(url ("binfile:" & f), "MacRoman")`. A change waits for the maintainer.
  `:vars` shows `(binary data, N bytes)`; a script can't be binary data.
  **`binaryEncode` and `binaryDecode` (built 2026-11-29, BIN-10, BIN-11), `binfmt.rs`,** from LiveCode's dictionary entries (docs only, CLEANROOM.md): format letters `a A b B h H c C s S i I n N m M f d x`, each with an amount or `*`; `s S i I f d` in the machine's byte order, `n N m M` big-endian.
  `h` and `H` put all their digits in one variable (observed in OXT-Beyond, 2026-12-25).
  Choices where the documentation is silent (Provisional): a number too big for its field keeps its low bits; text where a number is needed, or too few values, is an error; decoding stops where the data runs out.
  `binaryDecode(formats, data, var, ...)` compiles to its own op that writes the variables (the arguments after the data must be variable names); text and bits fill one variable per entry, and each number and hex digit its own (the documentation's rule; its own example disagrees, giving `i5` one variable; to confirm by running `binaryDecode("n2", ...)` in OXT); the result counts the variables filled.
  **Later (maintainer, 2026-11-29):** a more readable way to read and write multi-byte values and records, such as `the unsigned 32-bit big-endian integer at byte 5 of tData` as a container, and `record ... end record` layouts read into arrays; not designed further yet.
  **Also later (maintainer, 2026-12-02): typed reads from files and processes**, `read from file f for 4 bytes as signed integer`, `... for 8 bytes as float`, and the like (byte order to be stated or defaulted, as for `binaryDecode`), so a script reads numbers from binary files without `binaryDecode`; to design with the record layouts above, on top of `read from file` (STR-2).

**Kept (BIN-8, BIN-9):** custom properties hold binary data as it is (a built-in text property takes it as text); an image's `text` is its picture's bytes, as in LiveCode, saved with the stack (SFH-10); the view gives the backend an image's picture as a `data:` address with its type recognized from the bytes (PNG, JPEG, GIF, WebP, SVG; `base64::image_type`), never the bytes, and the page draws it.
**SVG in images (DRW-1, DRW-2, 2026-12-04):** `drawingSvgCompile(svg)` and `drawingSvgCompileFile(path)`, as LiveCode scripts write them.
  LiveCode's give a compiled drawing; ours give the SVG itself as binary data, with its namespace added if it has none.
  Assumed: text that isn't SVG is an error.
  **`the svgXML of` an image (DRW-3, maintainer, 2026-12-04)** holds SVG as text, since an image's `text` is a picture file's bytes; SVG set as the `text` becomes the `svgXML`, so LiveCode scripts run unchanged.
  **Pixels (DRW-4):** whenever the SVG or the image's size changes, the `text` is emptied and the view asks for pixels (`draw`); the page draws a PNG of the image's size and gives it back (`set_pixels`), and it becomes the `text`.
  On the screen the page shows the SVG itself, so it is sharp on any screen.
  SVG data that isn't UTF-8 stays in the `text` as its bytes, and is shown from there.
  `drawingSvgCompileIcon` isn't built.
  **Compiled drawings (DRW-5 to DRW-7, 2026-12-05):** LiveCode's compiled drawings ("LCD" data: a header, a table of floats, a stream of operations) are read from Seth Morrow's description of the format (`svgdraw-spec/`, CLEANROOM.md), never from its source.
  An image whose `text` is a drawing keeps those bytes (so `the text` gives them back, as in LiveCode, and a stack saves them), and the view gives the page SVG made from them (`drawing::to_svg`), one element a shape with the whole state on it; the "current colour" paint is the image's inherited backColor, or gray 192 (DRW-5).
  A conical gradient's stops are drawn reversed, as LiveCode draws them; a stroke width of 0 is a hairline.
  A wrong header shows nothing; a fault further on stops the drawing there, and what came before is shown (DRW-6).
  Import keeps an image's drawing (flags bit 22 with "LCD" data) instead of skipping it, and notes one that can't be shown whole (DRW-7).
  **Making drawings (DRW-9, DRW-10, maintainer, 2026-12-31):** `drawing_write::from_svg` turns SVG into such a drawing, from the same description and the SVG standard; the six samples come out as OpenXTalk's compiler makes them (same length, same shapes and state).
  It follows groups, `use`, `symbol`, simple style sheets (`rect`, `.name`, `#name`), gradients, clip paths, and SVG's own color names; a group's opacity goes to each of its shapes, as the format has none for groups (DRW-9).
  Text, pictures, filters, masks, patterns, and markers have no place in the format: they are left out and named (DRW-10).
  A gradient with a focal point is written as OpenXTalk's compiler writes it, so OpenXTalk draws its colors the other way round, as it does its own; it is named among what is left out, so an image already drawn is saved as its pixels.
  Not yet: a script's own way to ask for one (our `drawingSvgCompile` still gives SVG, which our images hold whole), `the imageData` of a drawing, its natural size as the formatted size, and `the paintCompression`.
**Painting in images (PNT-1 to PNT-3, maintainer, 2026-12-05; built 2026-12-11):** paint tools paint into image parts.
  `the enablePainting of` an image says whether painting in it is allowed; true by default (PNT-1).
  Painting adds its edits to the image's existing pixels: the result is those pixels plus the new strokes (PNT-2).
  If the pixels were made from the image's `svgXML`, they no longer match it once painting starts, so the first edit empties the `svgXML` and the image keeps its pixels as plain pixels (PNT-3).
**Better pixel painting than MetaCard's (PNT-5 to PNT-7, maintainer, 2026-12-11; built 2026-12-11):** the paint tools take back what HyperCard and MacPaint gave painters, which MetaCard and the engines after it dropped.
  HyperCard had Draw Multiple and Draw Centered from its first version, in the paint Options menu (HyperCard User's Guide, 1987, pp. 74, 180-181), before scripts could set them; it had no brush mirrors (the guide never mentions them).
  The maintainer made them an image's own properties (2026-12-11): `drawCentered` (true or false), `brushMultiples` (true or false), and `brushMirrors` (0 to 8); HyperCard's global `the centered` and `the multiple` work too, and either turns the way on.
  Draw Multiple (PNT-5): the line, rectangle, rounded rectangle, oval, and regular polygon tools leave a shape, all from where the drag began, each time the mouse has moved `the multiSpace` pixels (HyperCard's setting, default 1 as OpenXTalk keeps it; OpenXTalk's Dictionary says its tools draw one shape), and the last where it was let go.
  Brush mirrors (PNT-6): `brushMirrors` mirrors through the image's center, the first straight down and the others turned evenly from it, as a kaleidoscope's; the pencil, brush, eraser, and spray paint each stroke once for each reflection and turn they make, 2n times (1 mirrors left and right, 2 also top and bottom, 4 the diagonals too as MacPaint's Brush Mirrors could, 8 makes 16); a pixel is reflected about its center; anything but 0 to 8 is an error.
  Draw Centered (PNT-7): the line, rectangle, rounded rectangle, and oval tools draw out from where the drag began; the regular polygon always does, turned to point at the mouse.
  Still to read: HyperCard's script language documentation for `multiple`, `multiSpace`, and `centered` (when scripts could set them, and how `multiSpace` maps to the 1-to-8 spacing); MacPaint's manual for Brush Mirrors; observed behavior in HyperCard (an emulator) where the documentation is unclear.
**The paint tools (PNT-8, 2026-12-11):** `pencil`, `brush`, `eraser`, and `spray` paint where the mouse goes; `line`, `rectangle`, `rounded rectangle`, `oval`, and `regular polygon` draw a shape from the press to the release, hard-edged, as HyperCard's and MacPaint's were.
  A stroke paints in the image under the press whose `enablePainting` is true; with none there, in a new image as large as the card, as OpenXTalk makes one (observed in OXT-Beyond, 2026-12-11).
  The pencil, lines, and outlines paint the `penColor`; the brush, the spray, and the inside of filled shapes (`the filled`) the `brushColor`; the eraser makes pixels clear, as OpenXTalk's does.
  `drag` with a paint tool paints through every pixel on the way; the page sends the mouse's path on release and shows a dotted line along it meanwhile.
  HyperCard's tool names `round rect`, `roundrect`, `round rectangle`, `reg polygon`, and `spray can` choose OpenXTalk's `rounded rectangle tool`, `regular polygon tool`, and `spray tool`, as `the tool` reports them there (observed 2026-12-11).
  `undo` takes a stroke back: the picture before it, or the image a stroke made.
  Problems (an image whose picture isn't PNG, an SVG not yet drawn as pixels, no codec) are warnings, not errors, so a HyperCard stack dragging with a paint tool keeps running.
  PNT-18 (2026-12-19): the bucket fills the pixel pressed and all that touch it side by side in the same color with `the brushColor`; where there is no image the person's press does nothing, as filling the card would make the card-sized image PNT-17 avoids.
  PNT-19 (2026-12-19): the curve tool draws a line `the lineSize` thick where the mouse goes, as HyperCard's; when `the filled` is true its ends are joined and its inside painted with `the brushColor`.
  PNT-20 (2026-12-19): the polygon tool adds a corner at each click (or where a dragged side is let go), and the next side follows the mouse; a double click or Return ends it, the first corner closes it, Escape drops it. The page keeps the corners, and the engine paints them as a curve's points.
  PNT-21 (2026-12-19): the select tool chooses a box of an image's pixels. Dragging from inside moves them, the Delete key clears them, and `flip` and `rotate` with no image turn them; each is an undo step. The engine keeps the piece apart from the picture beneath (`PaintSelection`), until something else changes the picture.
  PNT-22 (2026-12-19): the lasso tool chooses the pixels whose centers are inside the shape drawn, closed from its end to its start; the rest is as for the select tool.
  PNT-28 (maintainer, 2026-12-23: the lasso's selection turned into a box when the mouse was let go): the lasso then snaps inward, as HyperCard's does (Vaughan, *Using HyperCard*, Que 1988, pp. 233-234; Goodman, *The Complete HyperCard 2.0 Handbook*, 3rd ed., Bantam 1990, pp. 201-202): blank pixels (clear or white) that blank space joins, side by side, to the edge of the loop are let go, so the selection hugs what is painted, and blank space closed in by paint stays.
  With the Option key (Alt), the whole loop is kept, blank space too, as in HyperCard; a loop round only blank space chooses nothing.
  The engine keeps the lasso's shape as a mask beside the piece (it turns with `flip` and `rotate`) and traces its outline once, along pixel edges, one closed loop per edge (holes too), turning only at corners; the view gives it as `paintSelectionPath`, an SVG path in pixels from the box's top left, so moving the piece changes only `paintSelection`.
  The page draws it as marching ants: black dashes over white, moving unless the person prefers reduced motion. The select tool's box has no path. An outline of more than 20,000 corners shows as the box.
  Not yet: the `text` tool, copying and pasting what is chosen; the Option key's other uses (PNT-28 has the lasso's). Patterns are PNT-30; Shift with the line tool is PNT-31.
**The brushes (PNT-12, 2026-12-11):** libreXTalk's own set, numbered 1 to 35 as `the brush`, `the eraser`, and `the spray` are (HyperCard's and LiveCode's shapes aren't ours to copy): 1 to 4 squares 8 to 32 pixels; 5 to 12 circles 2 to 32; 13 to 16 squares 1 to 6; 17 to 22 and 23 to 28 slanted lines, 4 to 32 long; 29 to 32 lines across; 33 to 35 circles 20, 28, 40. The defaults land on useful ones: brush 8 a circle of 8, eraser 2 a square of 16, spray 34 a circle of 28.
**MetaCard's brushes (PNT-23, maintainer, 2026-12-20):** brushes 1 to 36 are images 101 to 136 of the MetaCard IDE's Brushes stack (X11), kind `brush` in the picture pack (PIC-1), about their hot spot 16,16; our own set (PNT-12) is used when there is no pack.
  Every pixel that isn't clear paints in `the brushColor`, as OXT's Dictionary says; an image's id is a brush about its middle or its hotSpot, at most 256 pixels across.
  The numbers 1 to 36 are never images: ids start at 1 here and can't be changed, so the first images of a stack can't be brushes (a known limit).
  The spray's dots turn a quarter at random at each place; the view's `toolCursor` shows the brush's or eraser's shape as the pointer (the spray can and the bucket show OXTide's icons instead, TL-15).
  PIC-2: a script that chooses a tool also keeps brushes 8, 2, and 34, the defaults.
**Caps Lock for a precise cursor (PNT-24, maintainer, 2026-12-22):** with Caps Lock on, every paint tool shows a crosshair instead of its shape or icon, as Photoshop and other image editors do; the page reads Caps Lock from each key and mouse event (no polling), and a script's cursor still wins.
**Scripts hear the mouse while painting (PNT-13, maintainer, 2026-12-11; planned, not built):** OpenXTalk's paint tools hold back most mouse messages, which makes scripted painting and special effects hard; libreXTalk's should keep sending them (`mouseDown`, `mouseMove`, `mouseUp` to the image or card under the mouse), with a way for a handler to take the stroke over.
**A paint drag leaves the person's mouse as it is (PNT-14, 2026-12-11):** `drag` with a paint tool paints and doesn't change `the mouse` or `the mouseLoc`, so a script that paints while the person holds the button, following `the mouseLoc`, sees the button still down; with the browse or pointer tool, `drag` ends with the mouse up at its end point (EVT-8).
The Tour's Painting card paints this way: it stays in the browse tool, so its buttons work, and chooses its paint tool only around each `drag`.
**Painting shows as it goes (PNT-15, maintainer, 2026-12-11: live updating while the mouse is down, shapes too):** while the mouse is down with a paint tool, the engine paints the stroke so far into a copy of the image's pixels without keeping it (`Interpreter::paint_preview`), and the page draws them on a canvas in the image's place, the image hidden meanwhile, at most once a display frame however fast the mouse moves.
**A stroke stays in its picture (PNT-16, maintainer, 2026-12-18: painting past the picture made a new image over the Tour's card, which hid its controls):** one drag paints only in the image under its press, clipped to it; a script that paints a freehand stroke as many small drags (the Tour's Painting card) starts each piece from whichever end is in the picture and leaves out pieces wholly outside it, since a drag that starts off every image makes a new card-sized one (PNT-8).
**The person's press paints in the image there, or makes one that fits (PNT-17, maintainer, 2026-12-19):** a press on an image always paints in it, also when a button or another part lies over it; where there is no image, the paint shows while the mouse is down, and the release makes an image as large as the new paint with 4 pixels more on every side.
OpenXTalk makes a card-sized image there, which lies over the others and takes every later stroke; a script's `drag` still makes that one, for stacks that count on it. A stroke that leaves no paint, such as the eraser's, makes no image.
**More room to paint (EDM-14, maintainer, 2026-12-19):** dragging a selected image's handle with Option (Alt) crops it or adds clear pixels at that side, as `crop` does, where a plain drag scales it; while the mouse is down only the outline moves, and one `undo` takes back the size and the picture.
The Tour's Painting card, which paints by script in the browse tool, asks whether the click was in the picture's rect, since a press on its clear pixels goes to the card (IMG-4).
Each frame starts from the picture as it was at the press, so a shape (line, rectangle, oval, ...) grows and shrinks with the mouse and Draw Multiple's copies appear as it moves; a stroke with no image under the press shows where the new image will be.
Only the box of pixels that changed since the last frame crosses to the page, read straight from the WebAssembly module's memory (`xt_paint_preview`, `xt_bytes_ptr`, `xt_bytes_len`), not as text.
The stroke keeps its random numbers, so the spray's dots on release are the ones shown; the release paints the whole stroke once, one step for `undo`.
The Tour's Painting card does the same by script: its oval is painted again from the picture at the press each time the mouse moves.
**Soft brushes (PNT-25, built 2026-12-22, tested 2026-12-23; renumbered from PNT-24, which is Caps Lock's crosshair):** written for libreXTalk (maintainer, 2026-12-11: our own, not ported): a round dab whose edge fades with a hardness, stamped along the stroke every quarter of its width (`brushSpacing`, PNT-26). The setting is `brushHardness`, 0 to 100, default 100 (the old hard edge); it softens the round brushes and the round eraser, and leaves the pencil, square and slanted brushes, and the spray alone. A brush is round by its pixels, not its number (2026-12-23), since a picture pack numbers its brushes its own way: as wide as tall, at least 7 pixels, corners clear, and covering 65 to 99 percent of its square; so an image brush that is a dot is softened too. Its control is the Brush Settings palette (TL-24, 2026-12-23). Still to do: soft edges for the spray and for lines (`lineSize`).
**Brush spacing and opacity (PNT-26, PNT-27, maintainer, 2026-12-23: "add spacing and opacity to the Brush Settings palette too"):** libreXTalk's own settings, in no other dialect. `brushSpacing`, 1 to 200, default 25, is the distance between dabs as a percent of the brush's width; 25 is the spacing soft brushes always had, and a hard brush at 25 or less is still stamped at every pixel, so nothing changes until it is set wider. `brushOpacity`, 0 to 100, default 100: a freehand stroke (brush, eraser, pencil, spray) is gathered into a mask of how much of each pixel it covers, each pixel keeping the most any dab gave it, and laid over the picture once at that opacity, so a stroke never darkens where its dabs overlap; this also changed PNT-25's soft strokes, which used to build up. Lines and shapes are drawn solid as before. Each mirror of `brushMirrors` is its own stroke. Out-of-range values are an error, as for `brushHardness`.
**Tonal brushes (PNT-29, maintainer, 2026-12-23: "I still don't see any soft brushes"):** brushes 210001 to 210012 are libreXTalk's own, made in code by `crates/xt-core/src/tonal.rs` (circles, lines, and a hashed noise; no outside art), so the CLI, standalones, and the page all have them without a picture pack.
  They are chalk, charcoal, bristle fan, splatter, stipple, halftone dot, soft round, grass, leaf, star, hatching, and cloud; each pixel has a cover from 0 to 1.
  The ids follow the MetaCard Guide's advice to give custom brush images six-digit ids; an image of the stack with one of those ids comes first.
  A tonal brush is stamped every `brushSpacing` percent of its width along the path (the spray turns each stamp); the stroke keeps the most cover at each pixel and lays it down once at `brushOpacity`, as PNT-27 does.
  An image used as a brush (an id above 36) paints by its alpha when any pixel is part-clear, else by its darkness (black all, white nothing); MetaCard's 1 to 36 stay whole or clear.
  The eraser and the spray may be tonal too; the eraser takes away part of each pixel's alpha.
  The Tools palette's BRUSH # menu (and the eraser's and spray's) has MetaCard's 36, a line, then the 12 tonal brushes, each with its name as a toolTip; the Tour's Brushes card (card 300) has them as swatches.
**Patterns (PNT-30, 2026-12-23):** `the brushPattern` paints its picture tiled from the image's top left, in place of the brushColor, for the brush, the spray, the bucket, and the inside of filled shapes; `the penPattern` for the pencil, lines, curves, and outlines.
  A number from 1 to 104 is MetaCard's pattern from the picture pack (PAT-5), after an image of the stack with that id, then any image with it; a pattern's clear pixels leave the picture as it was.
  Brush Settings has a row of five patterns and None (TL-24).
**Slices (PNT-31, from the MetaCard Guide and OXT's Dictionary):** with Shift down, the line tool's end turns to the nearest of `the slices` angles about its start; a whole number from 2 to 360, 16 by default.
  A scripted `drag ... with shiftKey` holds Shift for the stroke too.
**brushSVG (PNT-32, 2026-12-23):** `brushSVG(<number>[, <color>])` gives a brush's picture as SVG, each covered pixel a 1-pixel square at its cover, for palettes to show it in their ink; a number that is no brush gives empty.
**Pictures and their pixels (IMG-1 to IMG-3, 2026-12-11):** an image keeps its picture as the bytes of its file, the smallest form and the one saved; pixels are made from it only when a script reads them or a tool paints (maintainer, 2026-12-11: binary data is kept in the most efficient form that doesn't cost compatibility or much speed, and media stays streamable).
  The codec is the `xt-image` crate, registered with `Interpreter::set_image_codec`, so `xt-core` keeps no dependencies; a program without it shows images but can't paint in them or read their pixels (IMG-1).
  It reads PNG of every color type, bit depth, and interlacing, with `tRNS`, from the PNG specification (W3C, second edition, 2003); GIF, JPEG (`zune-jpeg`), and WebP (`image-webp`) are read too, each a build switch, at 0.47 MB more WebAssembly together (2.63 to 3.10 MB, measured 2026-12-19); still planned: GIF and APNG with their frames (`frameCount`, `currentFrame`, `repeatCount`, and later sprites, in the spirit of Director's).
  Painted pixels are saved as PNG, as OpenXTalk saves them (its paintCompression is png): with a palette of 1, 2, 4, or 8 bits a pixel when the picture has 256 colors or fewer, so a black-and-white picture stays 1 bit; else RGB when nothing is clear, or RGBA, each row with the filter that leaves the smallest sum (IMG-2).
  Indexed color stacks (planned, maintainer, 2026-12-11): pictures of the 1-bit to 16-bit era, from Apple IIGS HyperCard, WinPlus, and early MetaCard, keep their palettes; painting in one would keep to its colors, and the IIGS's palettes per row are for its importer.
  `the imageData` (4 bytes a pixel: a zero byte, red, green, blue), `the alphaData` (1 byte a pixel), and `the maskData` (255 or 0) read and set the pixels as the image shows them, at the size of its rect, as OpenXTalk's Dictionary and OXT-Beyond give them; a new image is clear; setting the imageData keeps the alpha, but makes an image with no picture yet solid (IMG-3; observed 2026-12-19).
**Image files by command (IMG-5 to IMG-8, maintainer, 2026-12-19; from OXT-Beyond's dictionary, and observed in 9.7.1 the same day):** the parser reads them and `stdlib/images.xt` does the work, with `xtPictureAs` and `xtPictureInfo` from `xt-image`.
  IMG-5: `export <image>|<format> to <container>|file <path> [as <format>]` writes PNG, GIF, JPEG (our own baseline encoder, from ITU-T T.81; `the JPEGQuality`; clear pixels go on white, as observed), 24-bit BMP, or `paint` (the default: the smallest of PBM, PGM, and PPM), at the size shown; another object leaves the container alone and says so in the result; a file that can't be written is an error.
  IMG-6: `import paint from file` makes an image of the picture's size in the middle of the card, named after the file, its long id in `it`; PBM, PGM, and PPM become PNG, since no browser draws them.
  IMG-7: `prepare image` only checks that the image or file is there, as the page decodes pictures itself.
  IMG-8: `resolve image [id] x relative to <object>` searches as a button's icon does.
  IMG-9 (maintainer, 2026-12-19): `crop <image> to <rect>` cuts pixels off or adds clear ones, and scales nothing, as OXT-Beyond does; an image that shows a file, and one of more than 64 million pixels, is an error.
  IMG-10, IMG-11 (2026-12-19, as OXT-Beyond 9.7.1 does): `flip [<image>] horizontal|vertical`, and `rotate [<image>] by <degrees>`, counterclockwise about the center; the image grows to hold it unless its location is locked. Each new pixel takes the nearest old one.
  IMG-12 (maintainer, 2026-12-19): `export ... as PNG|GIF with standard palette`, `with optimized palette`, `with <n> color [optimized] palette`, and `with palette <colors>`, as OpenXTalk's dictionary has them ("export with palette"); each pixel takes the nearest color, with no dithering yet; the standard palette is our own (216 even steps and 40 grays).
  IMG-13: a JPEG photo is read and measured the way its Exif orientation turns it, as browsers show it.
  IMG-14 (maintainer, 2026-12-19; the name is OpenXTalk's dictionary's): `the colors` of an image is its picture's color table, read and set by place; only the table's bytes change (`xt-image/src/color_table.rs`), so a GIF keeps its frames, and a frame's own table changes where it has a color that changed. A picture with no table (a photo) gives empty, and setting it is an error. Undo takes it back while the stack is edited.
  SNP-1 (2026-12-19): `export snapshot from [rect <r> of] <object> [with effects] [at size <w,h>] to ...` asks the host to draw (`Host::snapshot`, answered later with a PNG file); the engine checks the rect and size, and keeps only what the rect shares with the object.
  The page builds the object out of sight (`snapshotPart`), writes it with the page's styles as an SVG `foreignObject`, and draws that on a canvas: tried in Chrome, Firefox, and WebKit, 2026-12-19. WebKit draws the pictures inside late, so there it draws again until nothing changes.
  DRW-8 (2026-12-19): `export` of an image that holds SVG or a drawing takes a snapshot of it, as it has no pixels of its own; `the imageData` of one still needs the page to have drawn it.
  SNP-2: `import snapshot` puts it in a new image without a name; `it` is its long id.
  Not yet: snapshots of the screen, choosing the place with the mouse, players and browsers in a snapshot.
  IMG-15 (2026-12-19): `the frameCount`, `the currentFrame`, `the repeatCount`, and `the palindromeFrames` of an image with an animated GIF (observed in OXT-Beyond 2026-12-19: any GIF's repeatCount is -1 until set, and a frame past either end is that end).
  The page plays GIFs by itself; when a script changes how one plays, the engine writes the file again in that order (`gif_file::replay`), or gives a PNG of the frame it stands still at, and `the currentFrame` is worked out from the time (`Playing::at`), so it can differ a little from the screen.
  IMG-20 (maintainer, 2026-12-19): `the imageData of frame 3 of image "Car"`, along with `the text of frame 3 of` it, read and set; the parser's `try_frame` leaves a variable named `frame` alone.
  Changing a frame writes every frame whole (`gif_file::with_frame`), so the ones drawn over it look as they did. `ImageCodec::frame_file` and `with_frame` name no format, for animated PNG later.
  IMG-21 (2026-12-19): `the frameDurations` and `the playRate` of an image, with the names and rules of OXT-Beyond's Dictionary (its developer told the maintainer of them). Saved with the stack, unlike there.
  Not yet: animated PNG and WebP, GIFs shown by `filename`, `constantMask`.
  IMG-22 (maintainer, 2026-12-23: "we can read PICT files now too? That would be fantastic!"): QuickDraw pictures, version 1 and 2, open as images everywhere, read by the reader of HyperCard stacks' PICT resources (MHC-19, `xt_image::pict`).
  A file is taken for one when, after its 512-byte header or at its start (a resource's bytes have no header), it has a frame that can be drawn (1 to 8192 pixels each way) and the version bytes `11 01` or `00 11 02 FF`; it is checked after every other format, so nothing with a signature is taken for one.
  The same picture in a MacBinary, AppleSingle, or BinHex file is read too (`xt_macfile::unwrap_file`, which opens no archives or disk images); its data is checked, not its type `PICT`.
  `import paint` keeps it as PNG, as it does PBM, PGM, and PPM, and the host is warned of what the reader draws only roughly or leaves out (`ImageCodec::notes`, `xtPictureNotes`: text, QuickTime pictures).
  `put url "binfile:..." into image` keeps a file's bytes whole as the image's picture (IMG-1), any format; `before` and `after` an image are errors.
  The engine shows a picture no browser draws (PICT, BMP, the portable formats) as a PNG made once per picture (`shown_as_png`); the page fetches a `.pict` or `.pct` named by `filename` and shows the PNG the engine makes of it (`xt_picture_png`).
  A page opened from disk (`file:`) can't fetch, so there a `.pict` named by `filename` isn't shown; importing it works.
  The page's file picker already offers `.pict` and `.pct` for the Mac type `PICT`. Pictures aren't written as PICT.
  The Tour's Pictures card shows a 64 by 48 version 2 PICT of our own, 212 bytes (maintainer, 2026-12-23), drawn with colors, ovals, and a packed bitmap.
  IMG-16 (2026-12-19): `the resizeQuality` of an image is normal (nearest), good (bilinear), or best (bicubic), from OpenXTalk's Dictionary; `Pixels::scaled` makes the pixels, and the page draws an explicit `normal` with hard edges. An image no script has set reads as `normal` but is drawn smoothly, as before.
  IMG-23 (maintainer, 2026-12-24; built 2026-12-25): the page shows pictures of 4 KB or more by Blob URLs, not base64 `data:` addresses.
  A host asks for it with `set_pictures_apart`; the view then has `picture:7` in `src` and `icons`, and the page reads picture 7's bytes once, straight from the engine's memory (`interp/apart.rs`, `web/picture-urls.mjs`).
  Equal data has one number, and so one URL; unchanged data keeps it between redraws; a number is never used again.
  A URL lives until no view has its picture and no `<img>` in the page's documents shows it (looked for a second later); then it is revoked.
  A browser often loads a new Blob URL after the next frame, where a `data:` address was in time, so new pictures blinked: the last drawing stays until they have loaded, at most about 100 ms (`#waitsForPictures`).
  Still `data:`: pictures under 4 KB (a Blob each costs more than the text saves); SVG (its text is read to draw it as pixels, DRW-4); patterns (drawn inside SVG pictures, which load nothing from elsewhere) and cursors; packs' pictures; and everything but the screen's view: snapshots, copied SVG, measuring, saved files. The engine never sees a `blob:` address.
  Measured on a 1500 by 1000 PNG of 4.5 MB, a button moved 40 times: a redraw took 66 ms before and 0.3 ms after in Chrome, 302 ms and 1 ms in WKWebView; the view's text went from 12 MB to 6 KB, the engine's memory from 112 MB to 50 MB (Chrome).
  IMG-18 (2026-12-19): `the centerRect` of an image, from OpenXTalk's Dictionary; the page draws it as a CSS border picture (`stretchCenter`). `the imageData` doesn't follow it yet.
  IMG-19 (2026-12-19): `the angle` of an image shows it turned, counterclockwise, about its middle (`turned.rs`; observed in OXT-Beyond: the rect grows to fit, `lockLoc` keeps it, 400 reads 40).
  The picture is never changed: the image keeps its size unturned in `xtUnturned`, and the page turns it with CSS, so a GIF goes on playing.
  Decided (maintainer): at 0 it has the size the person gave it, where OXT goes back to the picture's own.
  What changes its pixels keeps what is shown and makes the angle 0. An OXT stack's image angle is read and written.
  IMG-17: `the paintCompression` of an image is its picture's format; `dontDither` is kept and does nothing. The global `the paintCompression` isn't built: painted pictures are PNG.
  What OXT-Beyond does when an image's colors are set has not been observed; its dictionary doesn't say.
  Not yet: masks and metadata.
  Built 2026-12-11 (maintainer, the same day: an SVG no longer matches pixels painted over it, so it goes when painting begins): the stroke paints on the pixels the SVG was drawn as (on the page, DRW-4 has drawn them), the svgXML is emptied, and `undo` brings both back; where the SVG hasn't been drawn as pixels yet (in the `xt` program, which has nothing to draw SVG with), painting warns and changes nothing, so no picture is lost.
  The reverse is DRW-4: setting the `svgXML` draws new pixels from it, replacing any pixels there, painted or not.
  Assumed, to confirm when it is built: a compiled drawing (DRW-5) is treated the same way, its pixels becoming plain pixels on the first edit; painting with a paint tool needs user level 3 or more, as other tools do (choose).
  HyperCard's card and background pictures (planned, MHC step 3) are images, so `drag` with a paint tool (EVT-8) will paint in them once this is built.
**Clear pixels let the mouse through (IMG-4, maintainer 2026-12-18, as OpenXTalk does):** where an image's pixel is fully transparent, the point belongs to what is under it: `controlAtLoc` gives that control (observed in OXT-Beyond 9.7.1, 2026-12-18: the button under an image's clear half, the image on its opaque half), a click and `click at` go to it, and the pointer tool selects it; paint tools still paint in those pixels (maintainer, 2026-12-18).
  The page checks the picture's alpha under the mouse as it moves (an image clear there gets `xt-see-through`, `pointer-events: none`); the engine reads its pixels, so an SVG picture it hasn't drawn as pixels counts as opaque there, which matters only in edit mode.
Not yet: compression, `put` into a byte of wide text, putting a file's bytes into an image.

**The proposal it came from:**

- Values are UTF-8 text or arrays today, so a script cannot hold the bytes of a zip file, an image, or audio samples.
  Proposed: a third kind of value, **binary data** (`Value::Data(Rc<[u8]>)`), as LiveCode has binary strings.
  Text functions see data as text where it is valid UTF-8, and `the length of` counts bytes for data.
  Open: the exact conversion rules, `byte` chunks (section 6 lists them as not done), and how data shows at the prompt.

**base64 and compression**

- `base64Encode(data)` and `base64Decode(text)` (core functions in LiveCode), and `compress(data)` and `decompress(data)` (gzip in LiveCode).
  **Compression built (2026-11-29, ZIP-1 to ZIP-2):** the `xt-compress` crate registers `compress` (gzip: deflate from `miniz_oxide`, MIT OR Zlib OR Apache-2.0; a fixed header with no name or time, so the output is the same every time; CRC-32 and length at the end) and `decompress` (reads any gzip: optional header fields skipped; not gzip, cut short, or a checksum that doesn't match is an error).
  Checked both ways against the system's `gzip`.
  **Zip archives built (2026-12-23, ZIP-4 to ZIP-7, maintainer's decision):** `xt-compress`'s `zip` module reads an archive's entries and one entry's bytes in memory, from PKWARE's APPNOTE.TXT: the end record (its comment searched past) and ZIP64's, the central directory, local headers, stored and deflated entries checked against their CRC-32, and names in UTF-8 (bit 11) or code page 437 (ZIP-4); encrypted entries (bits 0 and 6, or AES's method 99), other methods, and archives split over several disks are refused with the reason (ZIP-5); a name that would leave the archive's folder (`..`, an absolute path, a backslash, a drive letter) is refused (ZIP-6); an entry over 256 MB, or claiming more than deflate's best ratio, is refused before inflating, and inflating stops at the claimed size (ZIP-7). It also writes small archives (for tests and later `xt package`). No new dependency. Its first use is zipped packages (PKG-18), through the helpers `xtZipEntries` and `xtZipEntry`.
  The web engine grew by about 57 KB. base64 is small and can be hand-written; compression needs a deflate implementation, for example `miniz_oxide` (check its license; it is pure Rust).
  Because the core has no third-party dependencies (section 12), compression lives in its own crate as a native standard-library module.
- **In stack files:** the `.xtstack.html` text form stores binary data as base64 (5.17).
  Data that does not compress already may be deflated first and marked so, for example `data-xt-encoding="deflate"`.
  Media that is already compressed (PNG, JPEG, MP3, video) is stored as it is: deflating it saves almost nothing, and the uncompressed form lets a browser show it (`<img src="data:image/png;base64,...">`).

**revZip (zip archives) and revXML (XML documents): drop-in libraries**

- revZip: the archive commands and functions (open an archive, add items from data or files, extract items, list items, close). revXML: the tree-based API (create a tree from XML text, read node contents and attributes by path, change and add nodes, produce XML text, delete a tree).
  Both are standard-library modules, built after the standard library layer exists (roadmap B), each in its own crate.
  Their file access goes through the `Host` and its permission rules.
  Matching their names and parameter order exactly is what makes them drop-in replacements.
- **Play sentences as MIDI (PLY-14, 2026-12-26), in the crate `xt-midi`** (a native function, LIB-6; no dependency): `playSentenceToMIDIData` reads the General Music library's notation (`docs/design/play-notation.md`) and gives a format 0 MIDI file, and `makeSMF` (`stdlib/media.xt`) writes one.
  Taken as proposed in the design's open questions, for the maintainer to confirm: capitals don't matter, the tempo is exactly 60,000,000 microseconds over the beats, and both names are the library's own.
  Other differences on purpose: instruments count from 1 in every bank (128 is the last of the first bank), a note ends before the same one begins again, no SMPTE offset is written, and a seventeenth part shares a channel.
  Not yet: reading MIDI files, and the timed event list.
- **`play` with instruments (PLY-15, maintainer, 2026-12-27):** `with instrument`, `from soundBank`, and `on channel` make the parser call `xtPlayMusic` (`stdlib/media.xt`), as `move` calls `xtMove`; without them `play` is as it was.
  The notes become MIDI data, which goes to the host as a foreign call (FGN-1, library `music`).
  An instrument is a name, part of a name (the first with it, as in the General Music library), or a number from 1.
  SBK-1 on macOS: `crates/xt-midi/src/apple.rs` plays with `AVMIDIPlayer`, on a thread of its own, loaded while the program runs; on Windows and Linux see SBK-15; without a player the nearest of our own voices plays (SBK-11).
  SBK-2 (2026-12-27): `crates/xt-synth` wraps RustySynth 1.3.8 (MIT) and only turns MIDI data and an SF2 bank into samples; `crates/xt-midi/src/rusty.rs` plays them through a sound file and the system's program (`run.rs`, which FluidSynth's player shares), second in the list, so on macOS it plays only what `AVMIDIPlayer` can't.
  `AVMIDIPlayer` throws an Objective-C exception for a damaged bank, which ended the program until it was caught (found and fixed 2026-12-27, `apple.rs`).
  Each player says which banks it `reads`, and one that fails to load leaves the music to the next. The tests' bank, `crates/xt-synth/tests/sine.sf2`, is ours, made by the test beside it. No test makes a sound; not tried on Windows or Linux by hand.
  SBK-15 (maintainer, 2026-12-27): `crates/xt-midi/src/command.rs` runs the person's own `fluidsynth` program, found on the `PATH`, as a script left it, or in Homebrew's and MacPorts' folders, after the system's player; it needs a bank file, can't go to a place or change its rate, and starts again to loop, with a short gap. Tried on macOS with FluidSynth 2.5.4; not on Windows or Linux.
  SBK-7: `the defaultSoundBank` is the first of `soundBanks()` until set; a named bank needs the permission for files (URL-3).
  SBK-12 (maintainer, 2026-12-27): players are replaceable modules with one contract (`Player` in `crates/xt-midi/src/player.rs`), the first that works in a list being used, so a synthesizer of ours or a C library through FFI can be added without changing anything above it.
  SBK-13 (maintainer, 2026-12-27): `the defaultSoundBank` is never empty: a bank is a file's path or `internal`, the sounds the player has itself (our own voices where there is no player); it names only a file that can play there.
  SBK-14 (2026-12-27): in a web page, and in the native app where its system has no player, `web/music.mjs` plays with webaudio-tinysynth (`web/vendor/`, Apache-2.0, unchanged), loaded at the first instrument from `xt-synth.js` beside the page (`tools/synth.mjs`); a standalone carries it, with its license, only if `usesInstruments` finds such words in its stack's text.
  SBK-14 with a bank (2026-12-27): `BankMusic` in `web/music.mjs` has the module `xt-soundbank.js` (`tools/synth.mjs`) make the sound a quarter of a second at a time; loaded when a script first names a bank in the page's files, and carried by a standalone if `usesSoundBanks` finds such words. In the native app the app itself plays banks.
  Heard in Safari on macOS (maintainer, 2026-12-27); measured in Chrome; Firefox not tried.
  Later: standalone settings to choose each such module (automatic, always, never) and the banks to include.
- **PLY-16:** `playPMD`, `PerformMusicData`, and each `playPMD_*` keep their names over `play`, last in the message path, so a loaded General Music library comes first; imports don't change scripts that use them.
- **PLY-17:** the AVMIDIPlayer extension's commands are ours on macOS, and `the loadedExtensions` has its id there, so that library plays unchanged.
- **Live MIDI (maintainer, 2026-12-31: midixt's names; built 2027-01-01, MID-1 to MID-8):** `stdlib/midi.xt`, and a library outside the engine (FGN-1), `crates/xt-midi-ports`; `web/midi.mjs` in a page.
  MID-1: the library (`midiPorts`) carries raw messages only, with the crate `midir` 0.11.2 (MIT, from RtMidi's design); decoding and sending are xTalk, the same everywhere.
  MID-2: `midiInputPorts` and `midiOutputPorts` give arrays from 1, ports count from 0; ours also opens one by name. On a Mac a thread of our own waits for news of ports, or the list would stay as it was at the start (seen on macOS 15).
  MID-3: a failure gives 0 and `midiLastError`, never a script error.
  MID-4: the senders hold values to what fits.
  MID-5: the elements and kinds are those midixt 2's `midiDecode` gave in OXT-Beyond, run 2027-01-01.
  MID-6 (ours): `midiOpenInput(port, callback)` sends `<callback> pPort, pEvent` to the object that opened it, by the callback standard. `xt` looks every 2 ms while such a port is open (a round trip took 2.9 ms on the maintainer's Mac); the app and pages are told at once, by `xt_host_event`.
  MID-7: SysEx, time, and sensing are ignored until `midiIgnoreTypes` says otherwise, as in RtMidi.
  MID-8: `midiVersion` is 2, and `midiLoadNativeLib` answers 1 and loads nothing.
  MID-9 (maintainer, 2027-01-01: report a missing library when a port is asked for, rather than not start): on Linux `linux.rs` loads ALSA's library (`libasound.so.2`) with `dlopen` at the first use, and talks to its sequencer itself, as `midir` links it; virtual ports work there too.
  MID-10 (maintainer, 2027-01-01: not every stack needs MIDI): the ports are the `midi` Cargo feature of `xt-cli` and `xt-app`, on by default; built without it, the handlers give 0 and `midiLastError` says so. Nothing is loaded, opened, or asked until a script uses one.
  MID-11 (ours; maintainer, 2027-01-01: a take's time counts from when recording starts, not from when the port opened): `midiStartRecording` and `midiStopRecording`; the host stamps each message on arrival, a callback and `midiPoll` go on meanwhile, and each event also has `time` (milliseconds) and `text`. Plain `midiPoll` stays as midixt's.
  MID-12 (ours): `midiEventText` gives a message in words.
  MID-13 (ours): `midiTakeToMIDIData` (`crates/xt-midi/src/take.rs`) writes a format 0 file with as many ticks in a beat as it lasts milliseconds, so timing is exact at any tempo; elements changed by a script count, not `bytes`.
  MID-14 (ours; maintainer, 2027-01-01): `midiPlayTake` plays a take to a port on a thread of the host's (`player.rs`), each message timed from the start so lateness doesn't add up; `midiStopTake` ends the notes that sound; the callback hears only the end. The thread waits out the last 20 ms in short sleeps, as macOS wakes one from a long sleep up to 5 ms late (measured 2027-01-01; 0.3 ms at worst now). A page gives the browser each message up to 200 ms early with its moment. `xt` doesn't end while a take plays.
  MID-15 (ours): `midiTakeFromMIDIData` (`take.rs`) reads formats 0, 1, and 2, tempos, film frames, running status, and RIFF-wrapped files. Not yet: what tracks, titles, lyrics, and time signatures say.
  Not tried yet: Windows, Linux, real instruments, and the app's window on a Mac.
- **revXML built (2026-12-26, XML-1 to XML-10), in the crate `xt-xml`** (native functions, LIB-6; its parser is hand-written, no dependency; the web engine grew by about 90 KB). Matched from the Dictionary and from OXT-Beyond 9.7.1's results.
  XML-1: `revXMLCreateTree`, `...WithNamespaces`, and both `...FromFile` (in `stdlib/xml.xt`, as native functions can't read files); UTF-8, UTF-16 by its byte order mark, and ISO-8859-1 by its first line.
  XML-2: spaces between elements are dropped until the element has had other text; `xml:space="preserve"` keeps them.
  XML-3: strict parsing gives `xmlerr, can't parse xml` and the reason on the next line; lenient passes over unknown entities, unclosed elements, and attributes without quotes.
  XML-4: a document's own entities work; one in another file is never read; all uses together may stand for 10 MB, and elements may be 256 deep.
  XML-5: paths, names without prefixes, and the depths, as observed: 0 is the children, not the node itself.
  XML-6: text outside ASCII comes back as UTF-8 data, as in OXT (`docs/oxt-quirks.md`).
  XML-8 (2026-12-26): XPath 1.0, hand-written from the W3C's recommendation (`xt-xml/src/xpath.rs`): all of it but `id()` and the namespace axis; `XMLEvaluateXPath` gives paths our other functions take, `XMLDataFromXPathQuery` the text; the Dictionary's `/a/[b]` and a last `/` are accepted.
  With two delimiters the first goes between the texts in a node and the second between nodes: a reading of the Dictionary, to check in OXT-Beyond, as are the paths of texts and attributes.
  XML-9 (2026-12-26): `XMLValidateDTD` and `XMLAddDTD` (`xt-xml/src/dtd.rs`), from the XML specification's validity rules, parameter entities included; default values aren't added to the tree, and nothing outside the text is read.
  XML-10 (2026-12-26): with `sendMessages`, the current card gets `XMLStartTree`, `XMLStartNode`, `XMLStartData`, `XMLEndNode`, and `XMLEndTree`, or else the `rev` names, once the whole document has been read; `XMLCreateTree` is a library handler for that.
  XML-7: the commands that change a tree; their result is the new node's path. A name XML can't have is refused, and `revXMLAppend` adds every element (OXT only the first).
  **Names (maintainer, 2026-12-26):** a library's own names are OpenXTalk's without `rev` (`XMLCreateTree`), and OpenXTalk's are synonyms, so imported scripts stay as they are; for every library, and later `speak` (`revSpeak`).
  Not built: messages while reading (`sendMessages`), DTD checking (`revXMLValidateDTD`, `revXMLAddDTD`), XPath, and `revXMLSetMaxEntityAmplification`.
- **SQLite databases built (2026-12-26, DB-1 to DB-5), in the crate `xt-database`**, as the first library outside the engine (FGN-1, `docs/design/foreign-code.md` section 9; maintainer: real SQLite, C included, and a trial for FFI). In `xt`, the native app, and (DB-6) web pages.
  DB-1: `openDatabase("sqlite", file, options)`; the options `binary` (always so here) and `uri`; extensions can't be loaded. It needs leave to use files (level 6) whatever the file, since SQL can open others (`ATTACH`).
  DB-2: `executeSQL` gives the number of records changed, or SQLite's message; several statements may follow each other; `commitDatabase` and `rollBackDatabase`.
  DB-3: `:1`, `:2` take values from variables: text as text, `*b` as a blob, one never set as NULL.
  DB-4: cursors read everything at once; `queryIsAtEnd` turns `True` when `moveToNextRecord` finds no more, not on reaching the last record.
  DB-5: text outside ASCII comes back as UTF-8 data, as for XML (XML-6).
  DB-6 (2026-12-26; maintainer: an optional module, as databases are common in web apps): in a page the same Rust code runs as a WebAssembly module of its own, `crates/xt-database-web` (1.1 MB, 477 KB compressed), which `web/database.mjs` loads at the first `openDatabase` from `xt-database.js` beside the page; a standalone page carries it only if its stack's text opens databases.
  SQLite works on files in the module's memory: the page puts a file in when it is opened, and writes it back on opening, `commitDatabase`, and `closeDatabase`, a quarter second after other changes, before a script reads a file, and when the page is left; never while a transaction is open.
  A file the page hasn't put in can't be opened, so an `ATTACH` it didn't see (a name worked out by the SQL) is refused rather than making an empty file that would replace the real one.
  A write-ahead logging file is opened with the ordinary journal; what is only in its `-wal` file isn't seen.
  Two tabs with the same kept database don't see each other's changes, and the last to write wins; a larger store (IndexedDB) and locking between tabs are for later.
  Building it needs a clang that makes WebAssembly: Linux's does, on macOS Homebrew's `llvm` (`tools/database.mjs`); without it the page is built without databases.
  Matched from the Dictionary and OXT-Beyond 9.7.1's results; one difference: text not encoded by the script is stored as UTF-8, where OXT stores the system's own encoding (MacRoman on a Mac), which other programs misread.
  Not built: other database servers, `revdb_...` names, `revDatabaseColumnLengths`, `revDatabaseConnectResult`, `revQueryResult`, and a third parameter for the column functions; the web page's databases (planned as a separate download).
- XML is also proposed as a second readable form of objects, next to JSON: `the XML of the properties of <part>`. Its exact schema is open.

**Styled text (step 1 built 2026-12-02, STY-1 to STY-5; design in `docs/design/styled-text.md`)**

- **Built:**
  `styles.rs`.
  A field's `text` stays plain; its styling is runs beside it (`Object::styles`, empty for plain text) (STY-1).
  Every change to a field's text keeps the styles: a character-level comparison (Myers, capped at 4,000 edits, else one block) keeps unchanged characters' styles, gives replacement text the style of what it replaced (so `replace` keeps every match styled), and gives inserted text the style before it (STY-2).
  Chunk properties `textStyle`, `textFont`, `textSize`, `foreColor`/`textColor`, `backColor`, `linkText`, `textShift` of `<chunk> of <field>`, read (the value, empty when unset, `mixed`) and set (STY-3); a field's own `textStyle`.
  `the htmlText of` a field or a chunk of one, read and set, LiveCode's tags as remembered (STY-4).
  `the styledText`: paragraphs, `runs`, `text`, `style`, `textStyle` as an array of names (STY-5).
  Stack files write a styled field's lines as its htmlText paragraphs and read paragraphs with tags back as styles (SFH-11).
  **Step 2 (STY-8, 2026-12-02):** the view gives a styled field's `runs` (text and style, colors as `#RRGGBB`); the page draws it as an editable block (`contenteditable`, `white-space: pre-wrap`) of spans built with `textContent` and CSS, never parsed HTML, with a textarea's `value`, `selectionStart`, `selectionEnd`, `setSelectionRange`, `readOnly`, and `disabled`, so keys, `tabKey`, selection, `openField`/`closeField`, and Browsing work as in plain fields; typing goes into the run at the caret; pasting and dropping give plain text, and the browser's own bold and italic shortcuts do nothing; clicking link text in a locked field sends `linkClicked` with its `linkText` (or its text).
  Plain fields stay textareas.
  **Step 3 (OXT-11, 2026-12-02):** imported OpenXTalk and LiveCode stacks keep their fields' style runs (fonts, sizes, styles, colors, shifts, links) and a field's own `textStyle`; a run that turns off its field's own style, pictures in text, metadata, and paragraph styles are noted as not kept.
  **References to chunks (STY-11, 2026-12-26, from the maintainer's Text Palette, which did nothing):** a reference held as text may name a chunk of a field (`char 1 to 5 of field id 3 of card id 2 of stack "Work"`), as in OXT-Beyond 9.7.1 (observed); the style properties are then the chunk's, and `select tRef` selects it.
  `Interpreter::step_chunk_ref` does this before the ordinary instruction runs; `chunk_reference` reads the text.
  **One style (STY-12, 2026-12-26):** `the textStyle["bold"] of` a field, another object, or a chunk is true, false, or `mixed`; setting it keeps the other styles, each run its own (observed).
  **Plain in a styled field (STY-13, 2026-12-26):** a run's own textStyle replaces its field's, so the page draws the field's on the runs without one; `plain` is kept in a run only when its field has a style of its own (OXT keeps it always), in styledText, in htmlText as `<plain>` (ours: OXT's htmlText loses it, and stack files keep text as htmlText), and in OXT stacks read and written; rtfText loses it.
  STY-22 (2027-01-01, observed): `metadata`, a run's, and a line's own (`paradata` in the engine, as `bgcolor` is for its color); different characters give the first one's, different lines empty; kept in htmlText, styledText, and OXT's files (a run's tag 27 and bit 15, a line's second word's bit 1); the page isn't sent it.
  **The selection (STY-9, 2026-12-03):**
  `the textSize of the selection` (also `the selectedText`, `the selectedChunk`) and the other styles, read and set.
  **A font name of more than one word needs quotes (FNT-3, maintainer, 2026-12-05):** `set the textFont to New York`, as some HyperCard stacks write it, is an error saying so, after any `set` of a property whose name ends in `font`, rather than reading the rest of the line as the name as HyperCard did; one bare word is still a variable's value.
  **Fonts (FNT-1, FNT-2, 2026-12-03):**
  `the fontNames` gives the generic names, then the installed fonts: `xt` and native apps ask the system (`crates/xt-cli/src/fonts.rs`), a web page measures common fonts, or lists them all through the Local Font Access API once the person allows it (`web/fonts.mjs`).
  The page draws a `textFont` with stand-ins of its kind after it.
  **Fonts named for their use (FNT-4, maintainer, 2026-12-24, from OXT-Beyond 9.7.1's Dictionary entries `fontNames` and `textFont`):** `the fontNames` lists `(Default)`, `(Menu)`, `(Message)`, `(Styled Text)`, `(System)`, `(Text)`, and `(Tooltip)` after the generic names, so a stack can ask for the font this system uses for menus, buttons, fields, and so on, without naming one system's font.
  Any name in parentheses (OXT's `(System UI Font - Messages)` too) is drawn in the system's font; `(Default)`, unlike empty, is a font of the object's own, so its owner's doesn't show through.
  Their sizes, which differ by use on a Mac, are left to themes (5.25).
  **The pseudoFonts (FNT-5, maintainer, 2026-12-24):** no font names are built in for each system; a global array property, `the pseudoFonts`, keyed by use (`Menu`, with or without its parentheses, in any case; any other key is an error), gives each use a list of fonts tried in order, then stand-ins of the first one's kind, then the system's; empty, as by default, is the system's font.
  It is the program's, not a stack's; `the textFont` keeps the name, which becomes fonts only when drawn (the view's `pseudoFonts`, read by `fontStack` in `web/fonts.mjs`; new ones redraw every window).
  **Text zoomed alone (FNT-6, maintainer, 2026-12-24):** a browser may zoom text and not the page (Firefox's View > Zoom > Zoom Text Only), which overflows a stack's fields, laid out for their text's size; no page can turn it off, so the page undoes it.
  `measureTextZoom` in `web/fonts.mjs` measures a line of 100px text in the page and on a canvas, which text zoom leaves alone; the ratio sets `--xt-text-scale` on the page's root to its inverse, and every pixel text size the page draws stacks and their windows with (`screen.css`, the IDE page's own CSS, a part's and a styled run's size) is `calc(size * var(--xt-text-scale, 1))`; line heights stay in pixels.
  A minimum font size grows only small text (6px measured against the zoom) and can't be undone.
  Either is checked when the page starts and when its window gets the focus or a new size, as a browser tells nothing when text zoom changes; a one-time note (kept in the page's storage) says what the page does and how to zoom everything instead (View > Zoom In, Command-plus or Control-plus).
  Browser parts are web pages of their own and keep the browser's zoom.
  Stack files add a CSS size to `<font size>`, which HTML stops at 7 (SFH-12), and browser parts do the same.
  **Step 4 (STY-6, STY-7, 2026-12-03):**
  `the RTFText` (`rtf.rs`) and `the markdownText` (`markdown.rs`, GitHub-flavored; the name is ours) of a field or a chunk, read and set; each block becomes lines (a heading bold and larger, a list item with a bullet, code in `monospace`).
  Checked on 7,622 fields of the maintainer's stacks: both keep every text exactly.
  Not yet: the other paragraph styles (alignment, lists, borders, tab stops of single lines), `textFont` and `textSize` inherited from groups, cards, and stacks.
  **Link colors (STY-10, maintainer 2026-12-22):** the global settings `linkColor`, `linkHiliteColor`, `linkVisitedColor`, and `underlineLinks` (defaults the page's usual link colors, to check against OpenXTalk), each overridden by a stack's own when not empty; the card's view carries the ones in force and the page draws links by CSS from them; a clicked link stays in the visited color while the page is open.
  A stack drawn dark has lighter link colors (#7DB0FF, #FF8A80 pressed, #C9A6F5 visited) where nobody set one, as the default dark blue could not be read there (2026-12-27); the properties still report the defaults.
  **Settings of single lines (PAR-1 to PAR-6, 2026-12-25, observed in OXT-Beyond 9.7.1; design in `docs/design/paragraph-settings.md`):**
  PAR-1: a line of a field may have a `firstIndent`, `leftIndent`, `rightIndent`, `spaceAbove`, and `spaceBelow`, kept beside the character runs in `Runs::lines`, empty when no line sets any.
  PAR-2: `the X of <chunk> of <field>`, read and set, is for the lines the chunk is in (a caret's line, for the selection): empty when not set, `mixed` when lines differ, `the effective X` the field's `firstIndent` or 0; values are whole pixels (rounded) from -32767 to 32767, spaces never negative; a whole field has only `firstIndent` (0 at first), and the others of a field are an error.
  PAR-3: settings follow their lines through any change of the text: whole lines are compared first, then the characters of those that changed; a split line gives them to both halves, joined lines take the first one's, and a new line takes those of the line before it (at the start, the one after).
  As the texts alone are compared, a line put before another (`put "x" & return before line 3`) takes line 2's settings where OpenXTalk gives line 3's, and of two lines alike it can't tell which one went.
  PAR-4: htmlText writes them as `<p firstindent="5" leftindent="10">`, as OpenXTalk does, styledText in each paragraph's `style`, RTFText as `\fi`, `\li`, `\ri`, `\sb`, `\sa`, 20 to a pixel; markdownText has no form for them; `.xtstack.html` files keep them as they keep htmlText (SFH-11).
  PAR-5: the view gives a field's `lines` (settings by line number); the page draws such a field, or one with a `firstIndent`, as a styled field with a block for each line, each holding its return so the text is the same; a deletion that takes a return is done by the page, not the browser, and a line more or less redraws the field.
  A styled field drawn again alone (WIN-43) now keeps its caret.
  PAR-6: OpenXTalk stacks: a field's `firstIndent` and its lines' settings are read and written.
  **Lists in fields (PAR-7 to PAR-11, 2026-12-26, observed in OXT-Beyond 9.7.1; `docs/design/paragraph-settings.md`):**
  PAR-7: a line's `listStyle` (disc, circle, square, decimal, lower or upper latin or roman, skip), `listDepth` (1 to 16), `listIndent`, and `listIndex`; `styles::list_marks` numbers them: no list ends them all, another style at a depth starts anew, a shallower line counts on.
  PAR-8: a depth or an indent without a style makes a line a disc one; no style, no depth; a listIndent takes the firstIndent's place; a listIndex isn't copied to a new line.
  PAR-9: the view gives each such line's `marker`; the page draws it before the text (`::before`, not part of the text), the text at `leftIndent` plus depth times 24 or the listIndent.
  PAR-10: htmlText has `<ul type>` and `<ol type>` with an `<li>` around each `<p>`, as OpenXTalk's; `.xtstack.html` keeps a `<p liststyle="...">` a line instead; RTFText has Word's list tables; web pages' own `<li>` without a `<p>` are read.
  PAR-11: in OpenXTalk stacks the style and depth share the alignment's word, and the listIndex follows the other settings, after a word of flags.
  **How single lines look (PAR-12 to PAR-15, 2026-12-26, observed in OXT-Beyond 9.7.1):**
  PAR-12: a line's own `textAlign`, `borderWidth` and `padding` (0 to 255), `borderColor`, `backgroundColor`, `tabStops`, `dontWrap`, and `hidden`; `the effective` of those a field has too is the field's; the border and color leave out the space above and below; a hidden line takes no room but stays in the text.
  The page spaces a line's tabs by its first stop only, as an unlocked field's; OpenXTalk uses each.
  PAR-13: `the backgroundColor of line 2` is the line's (kept as `bgcolor`), apart from its characters' `backcolor`, which `char 1 to -1 of line 2` sets; before, a line chunk set its characters'.
  PAR-14: htmlText has `align`, `bgcolor`, `nowrap`, `wrap` (dontWrap false), and `hidden` on the `<p>`, the last three whatever their value; RTFText has `\cbpat`, `\box`, `\qr`, `\tx`, and nothing for dontWrap or hidden.
  PAR-15: OpenXTalk stacks keep all of them byte for byte; hGrid, vGrid, and tabAlign of single lines are noted as not kept.

**The plan it came from:**

- `the styledText` (LiveCode's array form of runs and their styles), `the RTFText`, `the HTMLText` (a field's styled text as HTML, unrelated to the browser part's `htmlText`, 5.19), and GitHub-flavored Markdown, as forms of a field's text that can be read and set.
  These need fields to hold style runs (fonts, sizes, styles, colors, links), which they do not yet; the `.xtstack.html` form already plans to store field text as HTML paragraphs and spans (5.17).

**Suggested order:** (1) JSON with `the JSON of`; (2) `the properties of <part>`, so objects can be written as JSON; (3) the binary data value with base64; (4) compression and zip (revZip) in their own crate; (5) revXML and the XML form of objects; (6) the styled-text forms, after styled field text.

**Text to outlines (OUT-1 to OUT-4, maintainer, 2026-12-20):** the crate `xt-outline` (with `skrifa`, MIT OR Apache-2.0; not `ttf-parser`, which is no longer maintained, RUSTSEC-2026-0192) reads a font file's letters, and `textOutlines(text, font, size)` in `stdlib/outlines.xt` gives them as one SVG path; a program may leave the crate out.
  OUT-1: pixels from the first line's top left corner, the font's ascent above the baseline, its own line height, a thousandth of a pixel exact.
  OUT-2: kerning comes from the GPOS table's `kern` feature, or the older `kern` table when there is none.
  OUT-3: the font is given as a path or as bytes, since a web page can't read most installed fonts.
  OUT-4: a web font, or a file that isn't a font, is an error that says so.
  OUT-5 (maintainer, 2026-12-22): text outlines are an add-in module, the `outlines` Cargo feature of `xt-wasm` and `xt-cli`, on by default; built without it (`--no-default-features`), `textOutlines` is an error saying the program was built without text outlines. The web engine is about 150 KB gzipped smaller without it (1,253,389 bytes against 1,103,734, measured 2026-12-22). CI builds both. A standalone will choose its modules in the planned Standalone App Settings stack (`docs/design/standalone-settings.md`).
  Not yet: shaping for Arabic, Indic scripts, and ligatures (`rustybuzz`, as an option); WOFF files; a command that turns a field's or button's text into a graphic in its place; finding installed fonts.
