# Sound banks and MIDI playback (design)

Status: **agreed 2026-12-22** (maintainer); **built in part, 2026-12-27**: SBK-1 on macOS, SBK-2, and SBK-12 to SBK-15.
This is how roadmap item G3 (music, `the soundBanks`) gets its instruments.
The goal is General MIDI playback on every platform without making the engine or the web page much bigger.

## Decisions

- **SBK-1, the system's own synth where there is one** (maintainer, 2026-12-22: "that keeps the bulk down"): on macOS, Apple's AVFoundation audio (its sampler and MIDI player), which plays SoundFont 2 and DLS banks and has Apple's GS bank built in; on Windows, the system's MIDI synth (the Microsoft GS Wavetable Synth, with the Roland GS Sound Set in `gm.dls`).
  Nothing is bundled for these: the banks are the system's, used where they are installed (CLAUDE.md section 4, rule 3: we never ship them).
  For macOS the maintainer named `AVMIDIPlayer` (2026-12-26): it plays a MIDI file, or the same bytes from memory, with an SF2 or DLS bank, or with the system's own bank if none is given, and has play, stop, its place, its length, and its rate.
  That suits play sentences written as MIDI (`play-notation.md`, from the maintainer's General Music library); playing single notes live needs `AVAudioUnitSampler`.
  It would go in a small module as speech does (TTS-5), with the engine's own sample player (SBK-11) as the fallback.
- **SBK-2, our own synth elsewhere:** on Linux, the BSDs, and the web, playback is RustySynth (MIT, pure Rust, no dependencies), built as an add-in module outside `xt-core`, as the text-outline module is (OUT-1).
  A build without it plays `play`'s sampled voices as now.
  Built 2026-12-27: the crate `crates/xt-synth` (RustySynth 1.3.8), used by `crates/xt-midi/src/rusty.rs` in `xt` and the app (the feature `synth`), and by web pages as a WebAssembly module (145 KB, 56 KB compressed).
  In `xt` and the app it makes the whole piece into a sound file first, about 400 times as fast as it plays, and the system's program for sounds plays that; so a loop has a short gap, and going to a place or a new rate begins a new file.
  Windows has it too, for SoundFonts; its own synthesizer (SBK-1) isn't built.
- **SBK-3, where the bank comes from:** a stack's own bank (a file or URL it names) comes first; then, on Linux and the BSDs, the first SoundFont found in the usual folders (such as `/usr/share/sounds/sf2`, `/usr/share/soundfonts`, and the same under `/usr/local`); on the web, the default bank (SBK-5), loaded only when a stack plays music.
  With no bank, `play` uses its sampled voice and the host gets a warning.
- **SBK-4, Windows and a stack's own bank:** the Windows system synth can't load another bank, so a stack that brings its own SoundFont plays it through the RustySynth module there too.
  DirectMusic could load DLS banks, but it is deprecated, so it isn't used.
- **SBK-5, the web's default bank** (maintainer, 2026-12-22: "preferably smaller and compatible licensed"): GM.sf2 by Coolsteel (Fanon Soundfonts), 2.18 MB, public domain as its publisher states on Polyphone (to download and check when this is built).
  FluidR3Mono GM (SF3, about 12.6 MB, MIT, from Frank Wen's FluidR3) is the larger, better-sounding bank a stack or user can choose instead; its MIT notice is kept with it.
  FreeFont ("Free Font GM Ver. 3.2", 3.3 MB) is believed permissive by the maintainer, but its source and license notice are lost, so it isn't bundled; TimGM6mb is GPL-2 (Debian's packaging), so it isn't either.
  Any of them can still be loaded by a stack (SBK-7).
- **SBK-7, banks are a list that grows and changes at run time** (maintainer, 2026-12-22: loading one "can add to the available banks OR allow to replace a loaded one"): `the soundBanks` lists the banks loaded, the default first.
  A stack or the user can add a SoundFont 2, SF3, or DLS bank from a file or URL, replace any loaded bank (the default too) with another, or remove one, while running.
  An instrument comes from the bank a script names; with none named, from `the defaultSoundBank` (maintainer, 2026-12-22), which is the bundled or system bank at first and can be set to any loaded bank.
  If that bank has no such instrument, the host gets a warning and `play`'s sampled voice is used, as with no bank (SBK-3).
  Banks are loaded when first needed and let go when replaced or removed, so none is kept in the engine or the page.
  On macOS, AVFoundation loads SF2 and DLS; a bank it can't read (SF3, if so) goes to the RustySynth module, as on Windows (SBK-4).
  SF3 needs an Ogg Vorbis decoder in the module, and DLS outside macOS a DLS reader of our own (from the MIDI Manufacturers Association's published specification), both behind the module's build options.
- **SBK-8, a single sound is an instrument too** (maintainer, 2026-12-22): an audioClip or a sound file plays notes, pitch-shifted from its root note (middle C unless set), as HyperCard played any sound with notes; the built-in `boing` is one already.
  Such a sound can also be added to `the soundBanks` as a bank of one instrument, named by a script or made `the defaultSoundBank`, so it works wherever a bank's instrument does.
  The host's own player plays it (SBK-10).
- **SBK-9, at least 10 notes at once** (maintainer, 2026-12-22): a single-sound instrument (SBK-8) sounds at least 10 notes together, each pitch-shifted on its own, and so does every bank's synth; past the limit, the oldest note still sounding stops.
- **SBK-10, the host's player does the pitch-shifting and mixing** (maintainer, 2026-12-22: rather than building our own): the engine sends the host the notes and the sound or bank, not a finished recording as `play` does now.
  On the web, Web Audio plays each note as its own source at its own pitch; on macOS, AVFoundation's sampler loads the sound as an instrument; on Windows, Linux, and the BSDs, the RustySynth module plays it wrapped as a one-instrument SoundFont.
  Each brings its own polyphony and voice stealing; the engine's current renderer stays as the fallback for a host with none (as `xt` without the module, and tests), where SBK-9's 10 notes isn't required.
  This is for chords, which play sentences will get later (roadmap G3); until then several `play` commands, or several voices, can overlap.
- **SBK-11, HyperTalk's play always works with nothing added** (maintainer, 2026-12-22): `play` with a play sentence, in the built-in voices or with an audioClip as the instrument (SBK-8), is rendered by the engine's own sample player in `xt-core`, on every platform and in every build; no module or bank is needed for it.
- **SBK-6, through the Host trait:** the engine asks the host to play notes or a MIDI sequence with a bank, and stays without I/O; each host picks its synth by SBK-1 and SBK-2.

- **SBK-12, players are modules, and replaceable** (maintainer, 2026-12-27: as "just about everything else that's 'extra'", with FFI in mind): whatever plays MIDI data follows one contract, `Player` in `crates/xt-midi/src/player.rs` (load data with a bank, start, stop, place, length, rate, wait for the end).
  Each is a module of its own, listed in order; the first that can play it plays, with the bank named, or else the first bank it reads (2026-12-27: Windows has only a DLS bank, which RustySynth can't read), and a build or a program built on libreXTalk chooses its own list. With none, the engine's own voices play (SBK-11).
  The Windows synth will be one more; so will a C library such as FluidSynth, through `xt-ffi`, with nothing above it changing.
  From a script, a library in use can already take over by handling `xtPlayMusic` (the notes) or `xtPlayMIDI` (the data). Not yet: a script's player hearing `play stop`, telling `the sound`, or a script choosing among players; those come with FFI, when a player can be written in xTalk.
- **SBK-13, a bank is a path or `internal`** (maintainer, 2026-12-27: "the defaultSoundBank should always return something", though a player may make its sounds itself): `the defaultSoundBank` is never empty, and names what really plays.
  `internal` (the maintainer's word) is whatever plays, with its own sounds: the system's bank on macOS, TinySynth's synthesis in the browser, the engine's voices where there is nothing else. It is always the last of `soundBanks()`, and works wherever a path does.
  Setting `the defaultSoundBank` to empty goes back to what it was at first; `from soundBank` with empty is as if it weren't written, as in the General Music library.
- **SBK-15, a command-line synthesizer as a fallback** (maintainer, 2026-12-27; built 2026-12-27, `crates/xt-midi/src/command.rs`): FluidSynth, if it is installed and on the `PATH`, is one more player (SBK-12), run as a separate program and never bundled (it is LGPL; CLAUDE.md section 4, rule 4).
  The order: the system's own player, RustySynth, FluidSynth's command, the engine's own voices. A build without RustySynth goes straight to the command.
  It plays a MIDI file with a bank and ends when stopped; it can't start in the middle, so going to a place and changing the rate aren't there.
- **SBK-14, the browser's players** (maintainer, 2026-12-27): webaudio-tinysynth (g200kg, Apache-2.0, 43 KB, synthesized General MIDI) when no bank is named (built 2026-12-27), RustySynth when one is (built 2026-12-27; the bank is a file in the page's files, not a web address yet).
  It takes the place of SBK-5's default bank as what a page plays at first.
  Its own MIDI file player rounds the tempo down, so `web/music.mjs` reads the file and sends each message with its time.
  A standalone page carries only what its stack's scripts use, as for databases (DB-6). Later, standalone settings choose for each such module: automatic, always, or never; and which banks go in.

## Trade-offs

- A stack sounds different on macOS, Windows, and elsewhere, as the banks differ; the notes and timing are the same.
- Rendering MIDI to a sound file works with the RustySynth module; on macOS it would need AVFoundation's offline rendering, later.
- The DLS reader translates DLS articulations to the synth's SoundFont terms, which don't match exactly, so a DLS bank can sound slightly different than on macOS or Windows.
- RustySynth doesn't read SF3 (checked 2026-12-27). The fork that does, rustysynth-ext (MIT), decodes them with Symphonia, which is MPL-2.0 and outside our licenses, so SF3 waits for a permissive Ogg Vorbis decoder; the `fluidsynth` program plays them meanwhile.
- The module's WebAssembly size is measured when it is built, and it is loaded only when a stack plays music.

## The play command and playPMD (maintainer, 2026-12-27)

- **Wording:** `play "c4q (e g)h" with instrument "Nylon Guitar" from soundBank tPath on channel 3`; the maintainer chose `from soundBank`. What HyperTalk scripts say today doesn't change.
- **The bank:** with none named, `the defaultSoundBank`, which starts as the first bank found (on macOS most likely CoreAudio's Roland `.dls`).
- **The instrument:** a General MIDI or GS patch's name or number; part of a name is the first with it, as `lineOffset` finds it in the General Music library (maintainer: "Distorted" is Distorted Guitar).
- **playPMD** and `PerformMusicData` keep their names, in the standard library, over `play`; each `playPMD_*` plays with the system's synthesizer (built 2026-12-27 for macOS, PLY-15 to PLY-17). A stack that loads the General Music library uses that library's handlers, which come first in the message path.
- To make that library play here unchanged, `avmidiplay`'s commands are ours, and it is among `the loadedExtensions`.
