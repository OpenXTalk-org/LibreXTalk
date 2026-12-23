---
name: piano
type: object
layer: standard library, backend
status: built
synonyms: pianos, lowOctave, highOctave, octaveCount, hilitedNotes, addHilitedNotes, unhiliteNotes, hilitedNotesRefresh, colorNotes, chordFormula, chordPreset, chordPresets, lockToScale, lockToTonicWithScale, naturalsColor, whiteKeysColor, accidentalsColor, blackKeysColor, clickedHiliteColor, SVGIconPath, getChromaticNumberForNoteName, getSharpOrFlatToSharpAndFlat
rules: PNO-1, PNO-2, PNO-3, PNO-4, PNO-5, PNO-6, PNO-7, PNO-8, PNO-9, PNO-10, PNO-11
compat: OpenXTalk (the Piano Widget, org.openxtalk.widget.pianowidget, by Paul McClernan with suggestions from Bernd Niggemann)
platforms: all
---

# piano

A keyboard of MIDI notes the person plays with the mouse: libreXTalk's port of the Piano Widget by Paul McClernan, with suggestions from Bernd Niggemann (`org.openxtalk.widget.pianowidget`, version 1.3.7). It makes no sound of its own: pressing a key sends [`noteOn`](noteOn.message.md) and letting go [`noteOff`](noteOff.message.md), for a script to play the notes. A standard kind defined in the standard library with `part piano extends part`.

## Syntax

```syntax
create piano [<name>]
create widget [<name>] as "org.openxtalk.widget.pianowidget"
set the lowOctave of <piano> to <-1 to 9>
set the hilitedNotes of <piano> to <notes>
set the colorNotes of <piano> to <color> <notes>
set the chordFormula of <piano> to <half steps>
set the lockToScale of <piano> to <names>
```

## Description

Note 60 is middle C, C4. Notes are named by number (0 to 127), by name and octave (`C4`, `C#4`, `Db4`, `C#Db4`), or by name alone for that key in every octave. The piano writes names as the widget does: `C, C#Db, D, D#Eb, E, F, F#Gb, G, G#Ab, A, A#Bb, B`, then the octave (PNO-3).

- `lowOctave`, `highOctave`: the octaves shown, -1 to 9 (1 and 4 at first). Setting one past the other moves the other. `octaveCount` is how many are shown (PNO-2).
- `hilitedNotes`: the lit keys, by commas; read back as the numbers on one line and the names on the next. `addHilitedNotes` lights more, `unhiliteNotes` puts some out (PNO-4).
- `colorNotes`: lines of a color, a space, and notes, each key named getting that color; `reset` takes the colors away. Read back a line a color: the color, the numbers, the names (PNO-5).
- `chordFormula`: half steps from the key pressed that sound with it, as `4,7` for a major triad. `chordPreset` sets it by name from `chordPresets` (`Major Triad`, `Minor 7th`, `PowerChord`, ...) (PNO-6).
- `lockToScale`: the names of the keys that can be pressed; empty for all. `lockToTonicWithScale` makes one from a root and steps, as `C W,W,H,W,W,W` for C major (PNO-7).
- `naturalsColor` (`whiteKeysColor`), `accidentalsColor` (`blackKeysColor`), `clickedHiliteColor`: red,green,blue,alpha. `borderWidth` is the keys' outline, 0.5 at first, and the borderColor its color (PNO-8).

Pressing a key lights it and its chord and sends `noteOn` with their numbers and names; dragging across the keys plays each in turn; letting go sends `noteOff` with the same (PNO-9). A locked key does nothing. The web page draws the keys as the widget does (PNO-10). A stack from OpenXTalk opens with its Piano Widgets as pianos, keeping what they saved (PNO-11).

The piano's script can also call the widget's two handlers: `getChromaticNumberForNoteName(name)`, 1 for C to 12 for B, and `getSharpOrFlatToSharpAndFlat(name)`, which gives `D#Eb` for `Eb`.

## Examples

```xtalk
create piano "Keys"
set the hilitedNotes of piano "Keys" to "C4,E4,G4"
put the hilitedNotes of piano "Keys"
set the lockToTonicWithScale of piano "Keys" to "D W,W,H,W,W,W"
put the lockToScale of piano "Keys"
```

```output
60,64,67
C4,E4,G4
D,E,F#Gb,G,A,B,C#Db
```

```xtalk
on noteOn pNumbers, pNames
  play "harpsichord" (item 1 of pNumbers) & "q"
end noteOn
```

## Related

[`noteOn`](noteOn.message.md), [`noteOff`](noteOff.message.md), [`play`](play.command.md)
