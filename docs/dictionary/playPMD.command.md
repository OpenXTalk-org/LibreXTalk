---
name: playPMD
type: command
layer: standard library
status: built
synonyms: PerformMusicData, playPMD_AVMIDIPlayer, playPMD_FluidSynth, playPMD_videoClip, playPMD_Shell, playPMD_MCISendString, playPMD_MCISendString_Stop
rules: PLY-16, OXT-35
compat: OpenXTalk (the General Music library)
platforms: all
---

# playPMD

Plays notes with an instrument, a tempo, and a sound bank given in any order, as the General Music library does.

## Syntax

```syntax
playPMD [<notes>] [, "tempo <beats per minute>"] [, <instrument>] [, <bank path>]
playPMD "stop"
```

## Description

For scripts written for OpenXTalk's General Music library, which run unchanged; in new scripts [`play`](play.command.md) says the same: `play tNotes with instrument "Flute" from soundBank tPath`. A stack that loads the library itself uses the library's own handlers. Saving a stack in OpenXTalk's format turns the new forms of `play` into `playPMD` (OXT-35).

What is given is told apart by its looks:

- `tempo 90` is the tempo, up to 480; 120 if none is given.
- A General MIDI instrument's name, or three letters or more of one, is the instrument: `"Distorted"` is the first with that in its name, Distorted Guitar. `Boing` is libreXTalk's own voice.
- A path ending in `.sf2`, `.sf3`, or `.dls` is the sound bank. The path of a program to play with is left out.
- A number from 1 to 127 is the instrument, if it comes first and something follows it.
- The first of the rest is the notes, `c4q` if there are none. Given one thing only, it is the notes.

`playPMD_AVMIDIPlayer <notes>, <tempo>, <instrument>, <bank number>, <bank path>` and `playPMD_FluidSynth` take theirs in that order, and `playPMD_videoClip`, `playPMD_Shell`, and `playPMD_MCISendString` the first three. Here all play with the system's own synthesizer, or with FluidSynth's program where the system has none (see [`play`](play.command.md)). An instrument's number counts from 1; the bank number isn't used yet.

## Examples

```xtalk norun
playPMD "tempo 90", "c4q e g (c e g)h", "Nylon Guitar"
playPMD "Flute", "c5q d e", "/Music/Grand.sf2"
playPMD "stop"
```

## Related

[`play`](play.command.md), [`makeSMF`](makeSMF.command.md), [`gsInstrumentNames`](gsInstrumentNames.function.md)
