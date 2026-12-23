# The piano part (design)

Status: **built, 2026-12-23** (maintainer's request: "port that Piano Widget to LXT's part system"; the piano goes on the Tour's Music card).
The Piano Widget (`org.openxtalk.widget.pianowidget`, version 1.3.7) is the maintainer's own LiveCode Builder widget, written by Paul McClernan with suggestions from Bernd Niggemann.
The author gave permission to port its source (2026-12-23); the credit stays in the part's comments and its dictionary entry.
It is ported as a standard kind, `piano`, in `stdlib/parts.xt`, and drawn by the web page.

## Decisions

- **A standard kind that extends part, drawn by the page**, as the Gradient Ramp Editor's stand-in is (GRE-4): the keys are one SVG, not 128 child objects, so a piano is one object in the stack and one in the message path.
- **The page says which key, the engine does the rest.** The page knows where it drew each key, so it tells the engine `xtPianoPress <key>` and `xtPianoRelease`, only when the key under the pointer changes: dragging across the keys plays each in turn without a message for every move (no message flooding).
  The chord, the locked keys, the lit keys, and the names are xTalk in the definition, so the tests check them without a page.
  These two messages go to the definition even when the piano's own script handles `mouseDown` without passing it.
- **Every name is the widget's**: its properties, its synonyms (`whiteKeysColor`, `blackKeysColor`), `noteOn` and `noteOff` with an item list of numbers and one of names, and its two public handlers, as functions for the piano's script.
- **It makes no sound of its own**, as the widget doesn't: a `noteOn` handler plays the notes (the Tour's does, with `play`). A built-in voice later, with the sound banks (`docs/design/sound-banks.md`).
- **`play piano c4` stays the voice**: after `play`, the word is the voice, not the kind.
- **Where the widget's code and its documentation differ, the documentation is followed**:
  - a name with an octave (`D#4`) lights that key (the code dropped the 4);
  - `Eb4` and `D#Eb4` name the same key;
  - the lit keys and the scale both survive opening a stack (the code locked the scale after lighting the keys, which put them out);
  - a key's `noteOff` names the same keys as its `noteOn`;
  - pressing a key leaves the other lit keys lit (the code put out the shown octaves' lights);
  - the lit keys and colored keys read back in order of their numbers;
  - `hilitedNotes` is empty, not an empty line, when no key is lit;
  - the octaves out of -1 to 9 are an error rather than ignored.

  **Kept (maintainer, 2026-12-23):** asked whether any of these should go back to the old widget's code, the maintainer chose to keep them all as built, following the documentation.
- **A new piano** is 600 by 100 with octaves 1 to 4, as the widget's `OnCreate` makes it (its manifest's defaults 3 and 6 were its inner numbers).

## Rules

| Rule | What |
|---|---|
| PNO-1 | `piano` (plural `pianos`), a standard kind extending part, with the kind `org.openxtalk.widget.pianowidget`: a stack from OpenXTalk opens with its Piano Widgets as pianos, and `create widget as "org.openxtalk.widget.pianowidget"` makes one. A new one is 600 by 100, with no control frame (opaque, showBorder, and threeD false). After `play`, `piano` is still the voice. |
| PNO-2 | `lowOctave` and `highOctave` are -1 to 9 (1 and 4 at first); anything else is an error. Setting one past the other moves the other to it. `octaveCount` is how many are shown; setting it is an error. Octave -1 starts at note 0, octave 4 at 60 (middle C), octave 9 at 120 and ends at 127 (G9). |
| PNO-3 | Notes are named by number (0 to 127), by name and octave (`C4`, `C#4`, `Db4`, `C#Db4`), or by name alone for that key in every octave; anything else is left out. Names are written as the widget writes them: `C, C#Db, D, D#Eb, E, F, F#Gb, G, G#Ab, A, A#Bb, B`, then the octave. The piano's script can call `getChromaticNumberForNoteName(name)` (1 for C to 12 for B, -1 if it isn't one) and `getSharpOrFlatToSharpAndFlat(name)` (`Eb` gives `D#Eb`). |
| PNO-4 | `hilitedNotes` lights the keys named by commas (only the first line of what it is given, so a value read back goes back in) and puts out the others; it reads as the numbers on one line and the names on the next, in order, or empty. `addHilitedNotes` lights more and `unhiliteNotes` puts some out; both read as empty. `hilitedNotesRefresh` is kept; the page always shows the lit keys. |
| PNO-5 | `colorNotes` takes lines of a color, a space, and notes: each key named gets that color, replacing one it had; empty or `reset` takes every key's color away. It reads as a line a color, in the order of the colors: the color, the numbers, and the names. A line without a color is an error. |
| PNO-6 | `chordFormula` is half steps from the key pressed, by commas, that sound with it: whole numbers other than 0, the rest left out. `chordPreset` sets it from a name in `chordPresets` (`+Octave` 12, `-Octave` -12, `-Octave+Octave` -12,12, `PowerChord` 7,12, `Major Triad` 4,7, `Minor Triad` 3,7, `Minor 7th` 3,7,10, `Major 7th` 4,7,11); `...` or empty clears it, another name does nothing, and it always reads `...`. Setting `chordPresets` is an error. |
| PNO-7 | `lockToScale` is the names of the keys that can be pressed, by commas (octaves left off, numbers skipped, each once, as the widget writes them); empty unlocks all. `lockToTonicWithScale` takes a root, a space, and either half steps from it (1 to 11) or steps (`H` 1, `W` 2, `HW` or `WH` 3, `3H` 3, `2W` 4, `4H` 4, adding up), and sets the lockToScale to the root and those notes; reading it gives the lockToScale. Setting either puts every light out. |
| PNO-8 | `naturalsColor` (synonym `whiteKeysColor`), `accidentalsColor` (`blackKeysColor`), and `clickedHiliteColor` (empty for the hiliteColor) are red,green,blue,alpha, each 0 to 255 (an alpha left off is 255); anything else is an error. `borderWidth` is the keys' outline, 0.5 at first, any number from 0. The outline is the borderColor, black until it is set. |
| PNO-9 | Pressing a key lights it and the keys its chordFormula adds, and sends `noteOn` with their numbers and their names, each an item list, the key pressed first; letting go puts them out and sends `noteOff` with the same. Dragging to another key lets the last go and presses that one; dragging off the keys lets go. A locked key does nothing, and a chord's locked keys don't sound. |
| PNO-10 | The page draws the octaves shown as the widget lays them out: seven white keys an octave, the full height, and five black keys 0.646 as high, each a twelfth of an octave wide, at its 2nd, 4th, 7th, 9th, and 11th twelfths, with rounded bottom corners. A lit key is filled with the clickedHiliteColor, a colored key with its color, the others with the naturals' or accidentals' color. Keys past 127 are drawn faint and can't be pressed. Only when the key under the pointer changes does the page tell the engine. |
| PNO-11 | A Piano Widget from an OpenXTalk stack keeps what it saved: its octaves, chordFormula, lockToScale, lit keys, borderWidth, borderColor, and colors. |
| PNO-12 | (Planned) Writing a piano back into an OpenXTalk stack file as the widget, with its saved state. |

## Observed

The maintainer's demo stacks (Piano-Widget-Demo-1-3.rev, Piano-Widget-Demo-1-3-7.rev, PianoWidgetPalette.livecode), read with libreXTalk's own stack reader on 2026-12-23: six widgets, each saving `hilitedNotes` (an empty line), `chordFormula`, `lowOctave`, `highOctave`, `lockToScale`, `borderWidth`, `borderColor`, `clickedHiliteColor`, `naturalsColor`, and `accidentalsColor`.
`XT_PIANO_FOLDER=<folder> cargo test -p xt-stackfile pianos_from_demo_stacks` opens them as pianos and checks that each keeps those (the stacks aren't in the repository).

## Later

- PNO-12.
- A voice for `noteOn` without a script, with the sound banks.
- The keyboard: keys of the computer's keyboard playing the piano.
