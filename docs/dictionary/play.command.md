---
name: play
type: command
layer: engine, host
status: built
synonyms:
helpers: xtPlayMusic, xtPlayMIDIFile
rules: SND-2, SND-3, SND-4, SND-5, SND-6, SND-7, SND-8, SND-9, SND-10, PLY-15, SBK-2, SBK-14, PLY-19
compat: HyperCard, LiveCode
platforms: all
---

# play

Plays a sound, an audioClip, or notes in one of the built-in voices.

## Syntax

```syntax
play <sound> [looping] [tempo <beats per minute>] [<notes>]
play <notes> [with instrument <name or number>] [from soundBank <path>] [on channel <1 to 16>] [tempo <beats per minute>] [looping]
play audioClip {<name> | <path>} [looping]
play videoClip {<name> | <path>} [looping]
play stop
stop playing [audioClip|videoClip|ac|vc <name>]
```

## Description

The script goes on while the sound plays; [`the sound`](sound.function.md) is its name until it ends, then `done`, so `wait until the sound is "done"` waits for it. One sound plays at a time: a new one, or `play stop`, ends the last. `looping` plays it again and again until stopped.

`<sound>` is, in this order:

1. **An audioClip** of that name in the current stack. Its `text` is its sound file (WAV, AIFF, MP3, ...): `set the text of audioClip "ding" to url "binfile:ding.wav"`. `play audioClip` looks only for a clip; `play videoClip` plays a videoClip's sound (its picture isn't shown yet).
2. **A voice**, when notes follow or the name is one of the built-in voices: `harpsichord` (also `piano`), `flute`, `boing`, or `synthboing`. Any other name with notes plays the harpsichord, the default sound. A voice alone plays one middle C. `boing` is a recording (libreXTalk's own, not Apple's), pitch-shifted to each note: middle C plays it as recorded, an octave up twice as fast; a note shorter than the recording cuts it off, and a longer one is silent after it. The other voices are libreXTalk's own synthesis; `synthboing` is a synthesized boing.
3. **A sound file**, its path starting in the [`defaultFolder`](defaultFolder.property.md), with a file's permission (URL-3). In a web page, any file the page knows.

A MIDI file (`.mid`) is played by the synthesizer described under **Instruments** below, with [`the defaultSoundBank`](defaultSoundBank.property.md) (PLY-19). `play audioClip` and `play videoClip` take a file's path too, when no clip has that name.

A sound that can't be found or played puts the reason in `the result` (`can't find sound "x"`, `no such audioClip "x"`), as in LiveCode. A note that can't be read is skipped, as HyperCard skipped it, and the host gets a warning (WRN-1); only a tempo that isn't above 0 is an error.

**Notes** are written as in HyperCard (as remembered; Provisional unless marked confirmed): each note is a letter `a` to `g`, or `r` for a rest; then optionally `#` (sharp) or `b` (flat); an octave digit (`4` is the octave from middle C); and a length: `w` whole, `h` half, `q` quarter, `e` eighth, `s` sixteenth, `t` thirty-second, `x` sixty-fourth, which `.` makes half as long again and `3` makes a triplet. A MIDI number (`60` is middle C) may stand for the letter and octave. A note without an octave or a length takes the previous note's, as in HyperCard (confirmed). A `.` or `3` with no length letter before it (`e.`, `g3.`) isn't a valid note: it plays as long as the note before it (a quarter note if it is the first), like MIDI's running status, and the host gets a warning (WRN-1: `xt run --warnings`, or the browser console) rather than an error. Notes are separated by spaces. The tempo is quarter notes a minute, 120 unless given, as in HyperCard (confirmed); `tempo` may be left out.

**The notes need no quotes** (SND-5), as in HyperCard: `play harpsichord c4q e g# c5h.` takes the rest of the line as the notes, up to the end of the line or a `;`; a `\` or `¬` at the end of a line continues it on the next. On a `play` line a `#` written right after a note is a sharp, not a comment (a `#` after a space still starts one). Quoted notes, notes in parentheses, or a single word that isn't a note (a variable holding notes, `play flute tNotes`) are read as an expression.

**Instruments** (PLY-15): `with instrument`, `from soundBank`, or `on channel`, in any order, plays the notes with the system's MIDI synthesizer instead of the built-in voices.

- The instrument is one of the 128 of General MIDI, or a GS drum kit, by name or by number from 1: `"Nylon Guitar"` and `25` are the same. Part of a name finds the first with it: `"distorted"` is Distorted Guitar. [`gsInstrumentNames`](gsInstrumentNames.function.md) lists them.
- The sound bank is an `.sf2` file, on macOS a `.dls` file too, or `"internal"` for the player's own sounds, for this music alone; without it, or with empty, [`the defaultSoundBank`](defaultSoundBank.property.md) plays, which is the system's own until you set it.
- The channel is 1 to 16; 10 is the drums' in General MIDI.
- The notes may have all that [`playSentenceToMIDIData`](playSentenceToMIDIData.function.md) knows: chords, `(c e g)h`, several parts, loudness, pedal, and more.

On macOS, `xt` and the app play with the system's synthesizer. On Windows and Linux they have one of their own, RustySynth, which plays with a SoundFont (`.sf2`): the one you name, or the first one found in the system's folders (see [`soundBanks`](soundBanks.function.md)). It can't read `.dls` or `.sf3` banks; the `fluidsynth` program plays those, if you have installed it (SBK-15). With no bank to play, the app uses the web page's instruments, and `xt` its nearest built-in voice, for the notes it can read.

A web page has a small synthesizer (webaudio-tinysynth), which makes all 128 instruments itself; they sound more electronic. When you name an `.sf2` bank in the page's files, RustySynth plays it instead. The page loads each of them when a stack first needs it, and a standalone web page carries only those its scripts use. [`the sound`](sound.function.md) is `MIDI` while it plays.

`xt` plays sounds with the system's own player: `afplay` on macOS; `paplay`, `aplay`, or `ffplay` on Linux; PowerShell on Windows (WAV only). A web page plays them with an `<audio>` element, which browsers allow only after the person has clicked or typed in the page. A host with no sound plays nothing.

A handler named `play` still works when it's called with nothing after it.

On a web page, sounds from old Mac stacks (8-bit, at 22,255 or 11,127 samples a second) are turned into 16-bit sound at 44,100 just before they play, so Safari plays them at their speed (SND-8); the audioClip keeps its own samples.

Notes after an audioClip's name play on that sound's own samples, each shifted from the note the sound was recorded at, as HyperCard played notes on a stack's sounds: `play "Tricks" "c5 g4 c5h"` (SND-9). A sound with a loop keeps sounding through a long note by repeating its loop. Sounds from HyperCard stacks and AIFF files keep their recorded note; other sounds count as middle C.

With no notes, such a sound plays as middle C, as in HyperCard: one recorded as the C above plays an octave lower, at half speed (SND-10).

## Examples

```xtalk norun
play "harpsichord" tempo 160 "c4q e g c5h"
wait until the sound is "done"
play harpsichord c4q e g# c5h.
play "boing"
play "c4q e g (c e g)h" with instrument "Nylon Guitar"
play "c4q e g" with instrument 74 from soundBank "/Music/Grand.sf2" on channel 3 tempo 90
```

```xtalk
create audioClip "silence"
play "silence"
put the result
```

```output
audioClip "silence" has no sound yet
```

## Related

[`playPMD`](playPMD.command.md), [`the sound`](sound.function.md), [`the movie`](movie.function.md), [`audioClip`](audioClip.object.md), [`beep`](beep.command.md), [`player`](player.object.md)
