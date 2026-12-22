# Sound banks and MIDI playback (design)

Status: **agreed, not built, 2026-12-22** (maintainer).
This is how roadmap item G3 (music, `the soundBanks`) gets its instruments.
The goal is General MIDI playback on every platform without making the engine or the web page much bigger.

## Decisions

- **SBK-1, the system's own synth where there is one** (maintainer, 2026-12-22: "that keeps the bulk down"): on macOS, Apple's AVFoundation audio (its sampler and MIDI player), which plays SoundFont 2 and DLS banks and has Apple's GS bank built in; on Windows, the system's MIDI synth (the Microsoft GS Wavetable Synth, with the Roland GS Sound Set in `gm.dls`).
  Nothing is bundled for these: the banks are the system's, used where they are installed (CLAUDE.md section 4, rule 3: we never ship them).
- **SBK-2, our own synth elsewhere:** on Linux, the BSDs, and the web, playback is RustySynth (MIT, pure Rust, no dependencies), built as an add-in module outside `xt-core`, as the text-outline module is (OUT-1).
  A build without it plays `play`'s sampled voices as now.
- **SBK-3, where the bank comes from:** a stack's own bank (a file or URL it names) comes first; then, on Linux and the BSDs, the first SoundFont found in the usual folders (such as `/usr/share/sounds/sf2`, `/usr/share/soundfonts`, and the same under `/usr/local`); on the web, FreeFont (SBK-5), loaded only when a stack plays music.
  With no bank, `play` uses its sampled voice and the host gets a warning.
- **SBK-4, Windows and a stack's own bank:** the Windows system synth can't load another bank, so a stack that brings its own SoundFont plays it through the RustySynth module there too.
  DirectMusic could load DLS banks, but it is deprecated, so it isn't used.
- **SBK-5, the web's bank is FreeFont; nothing copyleft is bundled** (maintainer, 2026-12-22): "Free Font GM Ver. 3.2" (3.3 MB, SoundFont 2.01) is MIT or BSD licensed, the maintainer says; its file names no author or license (its info fields were read 2026-12-22), so its original copyright and license notice is found and kept with it before it ships.
  TimGM6mb is GPL-2 (Debian's packaging), so it isn't bundled; a stack may still load it by its own choice.
- **SBK-6, through the Host trait:** the engine asks the host to play notes or a MIDI sequence with a bank, and stays without I/O; each host picks its synth by SBK-1 and SBK-2.

## Trade-offs

- A stack sounds different on macOS, Windows, and elsewhere, as the banks differ; the notes and timing are the same.
- Rendering MIDI to a sound file works with the RustySynth module; on macOS it would need AVFoundation's offline rendering, later.
- DLS banks on Linux, the BSDs, and the web would need a DLS reader of our own (from the MIDI Manufacturers Association's published specification), later and only if a stack needs one.
- The module's WebAssembly size is measured when it is built, and it is loaded only when a stack plays music.
