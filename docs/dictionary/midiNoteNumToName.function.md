---
name: midiNoteNumToName
type: function
layer: standard library
status: built
synonyms: 
rules: PLY-15
compat: OpenXTalk (the General Music library)
platforms: all
---

# midiNoteNumToName

The name of a MIDI note by its number: 60 is `C4`, middle C.

## Syntax

```syntax
midiNoteNumToName(<number> [, "flats" | "drums"])
```

## Description

The black keys are sharps, or flats with `"flats"`. With `"drums"` or `"ch10"` it is what the note plays in a drum kit, or the number where it plays nothing. Empty for what is no note from 0 to 127.

## Examples

```xtalk
put midiNoteNumToName(61) && midiNoteNumToName(61, "flats")
put midiNoteNumToName(36, "drums")
```

```output
C#4 Db4
Bass Drum 1
```

## Related

[`midiNoteNameToNum`](midiNoteNameToNum.function.md)
