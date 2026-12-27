---
name: playSentenceToMIDIData
type: function
layer: standard library
status: built
synonyms:
rules: PLY-14
compat: libreXTalk
platforms: all
---

# playSentenceToMIDIData

Notes written as text, as [`play`](play.command.md) takes them, as the data of a MIDI file.

## Syntax

```syntax
playSentenceToMIDIData(<notes> [, <tempo> [, <instrument> [, <channel>]]])
```

## Description

The tempo is in quarter notes a minute, 120 if none is given. The instrument is a General MIDI name or number from 1 (a piano), which is also the default; 16384 and a kit's number is a drum kit. The channel, 1 to 16, is the first part's. Nothing is played: put the data into a file with [`makeSMF`](makeSMF.command.md), or into `URL "binfile:..."`.

Notes are written as for `play`, and capitals don't matter: `c4q e. g#5h r`. These forms come on top; `play` knows them when it names an instrument, a sound bank, or a channel:

- `(c4 e g)h` is a chord.
- `cq@5` sounds for 5 tenths of its length, `cqv8` is 8 tenths as loud as can be. Both carry on to the next notes. `cqe` ties a quarter to an eighth, and `cq5` is one of five in the time of four.
- `$25` starts another part from the beginning, on instrument 25, and `$25v5` at half the volume. `t150` plays at 150 percent of the tempo from there on.
- `o5`, `lh`, `v8`, and `@8` set the octave, the length, the velocity, and how long notes sound.
- `#cf` sharpens every C and F from there on, `_be` makes them flat, `^c` natural; `~-2` transposes by two semitones down.
- `p0` to `p10` pans from left to right, `p0w10` during a whole note. In the same way `m` is vibrato and `y` expression. `h1` presses the pedal, `h0` lifts it, `z1` is reverb.
- `//` begins a comment, up to the end of the line. `//c`, `//i`, and `//s 3/4` put a copyright, a text, and the time signature into the data.

A word that can't be read is left out. From the General Music library.

## Examples

```xtalk
put playSentenceToMIDIData("c4q e g (c e g)h", 120, 1) into tData
put byte 1 to 4 of tData
put the number of bytes of tData > 60
```

```output
MThd
true
```

## Related

[`makeSMF`](makeSMF.command.md), [`play`](play.command.md)
