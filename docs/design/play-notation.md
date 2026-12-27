# The play sentence, extended (design, first draft)

Status: **draft from the maintainer's `org.openxtalk.library.generalmusic` 1.0.0 (read whole, 2026-12-22), not yet checked against HyperCard's own play sentences or UDI's original makeSMF.**
This is roadmap G3's notation. It is a superset of HyperTalk's `play "voice" tempo n "notes"` sentences, extended with forms that map straight onto MIDI, as UDI's makeSMF (2002, public domain) and the maintainer's changes to it do.
Rule ids: PLY-14 is the reader and the MIDI file writer (built 2026-12-26, `crates/xt-midi`); the rest are assigned when built.

## Where this comes from

| Source | What it gave | License |
|---|---|---|
| `generalmusic.livecodescript` 1.0.0 (the maintainer's, with "a slightly modified version of UDI's makeSMF") | the grammar below, the SMF writer, GM name tables, SF2/DLS readers | **MIT/BSD, copyright the maintainer, from about 2020** (stated 2026-12-22); it includes variations on UDI's public-domain PlayPMD and makeSMF. The maintainer's own parts may go into the repo under its MIT OR Apache-2.0 license; UDI's remain public domain |
| UDI's makeSMF (2002-07-14 to 2002-12-06) and playPmd (2002-12-08) | the notation and the SMF layout (via the file above) | public domain, per UDI's announcement (2002-08-20) |

## 1. What a sentence is

Words separated by white space (space, tab, return). Each word is one note, chord, rest, setting, or comment. State is **sticky** per part: octave, duration, gate, velocity, key shifts. Each part starts with octave 4, duration `q`, velocity 127, gate 10, no key shift, time 0.
A first line `//pmd,<?>,<tempo>,<instrument>` (items 3 and 4) sets the tempo and instrument for that sentence.

## 2. Forms (from makeSMF)

| Form | Meaning | MIDI |
|---|---|---|
| `C` to `B` | pitch name, upper case | note on and off |
| `#` `##` / `b` `_` `__` / `^` after the letter | sharp, double sharp / flat, double flat / natural | pitch ±1, ±2 |
| digit(s) after the pitch | octave, sticky; C4 = 60 | |
| a bare number (`60`) | MIDI pitch number | |
| `w h q e s t x` | duration whole to 128th: 960, 480, 240, 120, 60, 30, 15 ticks (240 ticks a quarter) | |
| letters run together (`qe`) | durations added (a tie) | |
| `.` `..` after | dotted, double dotted | |
| `/n` or a digit 2 to 9 after | divided beat / n-plet (`q3` a quarter triplet); a digit then `.` is the "3 over 2" form | |
| `@n` | gate time in tenths of the duration (10 = full), sticky | note off at start + duration × n / 10 |
| `vn` | velocity 0 to 10, ×12.7, capped 127, sticky | |
| `(C E G)` then optional `q@8v9` | a chord, up to 32 notes; each note may carry its own duration, gate, velocity; the chord's own after the `)` | |
| `R` or `0` with a duration | rest | |
| `On` | set the octave | |
| `Ldur` | set the default duration (none given: `q`) | |
| `@n`, `Vn` | set default gate; set default velocity (0 to 10; `V` alone is 127) | |
| `Tn` | tempo as a percent of the start tempo (`T100` = as started); first part only | FF 51 |
| `$n` | start a new part (a new channel) on instrument n; `$nVm` also sets part volume m (0 to 10) | bank select (CC0, CC32), program change, CC7 |
| `$` with n ≥ 16384 | a drum kit on channel 10 (n − 16384 is the kit's program) | |
| `Pn d n d n` | pan, ramped over the durations | CC10 |
| `Mn d n …` | modulation (vibrato) ramp; a bare `M` turns it off | CC1 |
| `Y` | expression, set or ramped | CC11 |
| `H` | hold (sustain) pedal: `H0` off, `Hn` on, with an optional duration | CC64 |
| `Zn` | reverb on (`Z1`) or off | CC91 |
| `#CF` / `_BE` / `^…` | key signature: sharpen or flatten those letters from now on | |
| `~n` | transpose by n semitones (signed) | |
| `//` or `\|\|` line, `/* */` or `\|* *\|` block | comments | |
| `//c text`, `//i text`, `//s n/d` | copyright, text info, time signature | FF 02, FF 01, FF 58 |

A new part restarts its own time at 0, so parts sound together. The parts are merged by time into one track.

## 3. The SMF it writes

Format 0, one track, 240 ticks per quarter (`MThd 00000006 0000 0001 00F0`). Before the notes: copyright, info, and time signature events, an SMPTE offset (FF 54), the tempo (FF 51), all controllers reset (CC121). Events are sorted by time, written with variable-length deltas, then `FF 2F 00`. Each part begins with bank select MSB (CC0 = instrument ÷ 128), LSB 0, program change (instrument mod 128 − 1), reverb 0, expression 127, pan 64.

## 4. playPMD, the arguments

`playPMD` takes its arguments in any order and tells them apart by what they look like: a number 1 to 127 is the instrument (first only); `Boing`, `HyperBoing`, `Flute`, `HyperFlute`, `Harpsichord`, `Hypsichord` are HyperCard's three voices, played from a three-patch `HyperSounds.sf2`; a General MIDI instrument name; a drum-kit name (`Standard Kit`, `Room Kit`, … `SFX Kit`, `MT-32 Kit`); `tempo n` (1 to 480); a path ending `.sf2` or `.dls` (the bank) or any other path (a player program); anything else, first, is the notes.

## 5. Other functions in the library (to become built-ins or a standard library)

Note and name tables: `midiNoteNumToName` and `midiNoteNameToNum` (sharps, flats, and the drum names on channel 10), `gsInstrumentNames`, `gsPatchNumToName`, `controllerNumToName`, `midiControllerNames`. Time: `BPMppbDurationToMillisecs`. Files: `getMIDIHeader` (parse a header), `setMIDIHeader`, `setMIDItrack` (an event list to a track), `wholeNumToVLQ`, `VLQtoWholeNum`. Banks: `getRIFFHeaderInfo`, `isSF2orDLS`, `getSF2Info`, `getSF2Instruments`, `getDLSInfo`, `getDLSCopyRightInfo`, `getDLSEngineersInfo`, `getDLSInstruments`, `scanStdSoundBankDirectories` (macOS `gs_instruments.dls` and `~/Library/Audio/Sounds/Banks`, Windows `gm.dls`, Linux `FluidR3_GM.sf2` or `default.sf2`).

### 5a. The rest of the library the maintainer wants taken (2026-12-22)

All of section 5 comes over, rewritten in Rust (not ported line by line; section 6 lists what not to copy), as a small crate `xt-midi` (or a module in `xt-core` if it stays small) with the words below as built-in functions. In particular:
1. **Instrument names from banks:** `getSF2Instruments` and `getDLSInstruments` (and `getSF2Info`, `getDLSInfo`, `getDLSCopyRightInfo`, `getDLSEngineersInfo`). Output: one line per preset, `bank-program name` (`0-1 Piano 1`), sorted by bank then program, drum banks marked. Written on a real RIFF chunk walker (SF2: `INFO` and `pdta/phdr`; DLS: `lins` list, `ins `, `insh` with its bank and program fields, `INAM`) that reads from bytes, so it works on a file, a URL's bytes, or the web. SF3 presets read the same way; the samples need not be decoded to list names.
2. **MIDI numbers to ABC notes and back:** `midiNoteNumToName` and `midiNoteNameToNum` give the pitch word the sentence uses (`C#4`, or `Db4` with the flats option; 60 is `C4`), including GM drum names on channel 10. The same tables turn an event list into a sentence's note words (with a duration letter chosen from the ticks).
3. **Name lists:** the 128 MIDI controller names (`midiControllerNames`, `controllerNumToName`), the GM instrument names, the GS drum kits, and the GM drum note names (`gsInstrumentNames`, `gsPatchNumToName`). As data tables in the crate, one source for the function results, the IDE's menus, and `play`'s instrument-by-name lookup.
4. **Standard bank locations** (`scanStdSoundBankDirectories`): a table by platform of where soundfonts live, with the fallback order (the stack's own bank, the user's `~/Library/Audio/Sounds/Banks`, the system's, then the bundled one); read through the Host trait, never from `xt-core` directly.
5. **Backends and fallbacks** (what `playPMD` does now, to keep as the model): macOS AVMIDIPlayer, else FluidSynth; iOS AVMIDIPlayer; Android the media player; Linux FluidSynth, else a command-line player (`wildmidi`, `timidity`); Windows FluidSynth, else `mciSendString`; the web none. libreXTalk's order is SBK-1 and SBK-2 instead (system synth, else RustySynth), and its last fallback is the engine's own sample player (SBK-11), so a sentence always sounds. `play stop` and `play clear` stop and clean up whichever is in use.

## 9. The timed event list (the maintainer's, to be added to the library later)

The maintainer has their own **millisecond-timestamped MIDI event list**, to sit between a play sentence and MIDI data: sentence → timed list → MIDI file, and back. The only trace in `generalmusic` 1.0.0 is `setMIDItrack`, which takes lines of the form `<timestamp> noteon <channel> note=<n> …` and `<timestamp> noteoff <channel> …` (a chord is several notes on a line). The full format is **not specified yet**; it is the maintainer's to give. What the engine should plan for:
- It is the form `play` hands to a host (SBK-6) and what a script can read, edit, and write (`the playEvents of …`, a name to be chosen); an array or a text list, both with the same content.
- Milliseconds lose the beat grid: going back to a sentence or to a MIDI file with the original ticks needs a tempo map (a list of tempo changes with their times), so the list carries tempo events, and a file's tick resolution is chosen when writing.
- One event model for the SMF reader, the SMF writer, the sentence parser, and this list, so each is a conversion to or from it, never to each other.
- Open: field names, how channels and parts, program changes, controllers, pitch bend, lyrics and markers are written, and whether the time is a whole or fractional millisecond.

## 6. Things in the source that look wrong (do not copy; decide each)

- **Tempo constant:** `590000 * 100 div tempo` is 59,000,000 µs, not 60,000,000, so playback runs about 1.7 % fast. Use 60,000,000 ÷ BPM.
- **`~`, `^`, `L`, `@`, `V`:** `^` reuses the last `altShift` instead of resetting it; `L`, `@`, `V` fall through to the end of the loop instead of moving on (harmless, but the word is dropped late).
- **`wholeNumToVLQ`** treats 127 as two bytes (`< 127`); `VLQtoWholeNum` is marked broken by its author.
- **`BPMppbDurationToMillisecs`:** `e3` returns the quarter triplet, `t.` has no `return`, `t3` is unreachable, `x` and `x3` return the triplet.
- **`getSF2Instruments`** reads a fixed 500 presets and strips punctuation from names; `getSF2Info` and the DLS readers scan for four-letter codes anywhere in the file instead of walking RIFF chunks, so they can misread. A proper RIFF chunk walker replaces them.
- **`setMIDItrack`** hard-codes program 25 (GS drum kit) and velocity 127.
- Pitch names are **upper case** only (`C4q`); HyperCard's are written lower case (`c4q`) in its manual. Whether HyperCard's `play` is case-blind is **to check** against its own stacks.

## 7. What libreXTalk does

- A Rust parser (`xt-core`, no I/O) turns a sentence into a list of timed events (ticks, 240 a quarter), with errors that say the word and its place; a writer turns the events into a Standard MIDI File and a reader does the reverse (a MIDI file to an event list and back to a sentence where it can).
- Every form of HyperTalk's sentence (notes `a` to `g`, `#`, `b`, octave, `w h q e s t x`, `.`, `3`, `r`, `tempo`) must give the same notes as HyperCard; the extra forms above come on top and never change what a HyperTalk sentence means.
- The engine's own sample player plays the events with the built-in voices when no bank or host synth exists (SBK-11); a host synth gets the events (SBK-6).
- Instrument names resolve through the banks in `the soundBanks` (`docs/design/sound-banks.md`), from the RIFF walkers for SF2 and DLS.

## 8. Questions for the maintainer

1. **License, answered 2026-12-22:** `generalmusic` is MIT/BSD, the maintainer's copyright (about 2020), with variations on UDI's public-domain code; keep the copyright line and the notice in anything taken. **`HyperSounds.sf2` is left out of the repo and of every build (maintainer, 2026-12-22): a user can load it later as a bank if they want it** (`the soundBanks`, SBK-7); the names `Harpsichord`, `Flute`, and `Boing` then play the engine's own built-in voices unless a loaded bank has them. The maintainer built it from a version by Rebecca G. Bettencourt (of OpenXION), and calls the samples "pretty much public domain". It is not bundled, so no license is needed from us, but a user who loads it takes on its terms; the reason it stays out is that HyperCard's original harpsichord and flute samples were Apple's, and Apple's HyperCard resources are not usable (CLAUDE.md). The built-in `boing` is the maintainer's own recording and is not in question.
2. Case: accept lower-case pitch names as HyperCard does? (Proposed: yes, upper or lower; `B` and `b` are the one clash, `b` after a letter is flat, `b` first is the note.)
3. Fix the 59,000,000 tempo constant (proposed: yes), and keep 240 ticks a quarter?
4. Names for the engine's forms: a `play` sentence only, or also `the playSentenceToMIDIData of …`, `midi data of`, `write midi …`? (Proposed: keep `playSentenceToMIDIData` and `makeSMF` as compatibility names.)
6. The timed event list (section 9): please send its format, or a few example lists, when you can; until then it stays a placeholder.
5. Is `FreeFont.sf2` (the FluidSynth library's fallback) cleared to ship? The sound-bank design says its license notice is lost, so it is not bundled.
