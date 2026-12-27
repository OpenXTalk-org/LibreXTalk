---
name: midiNoteNameToNum
type: function
layer: standard library
status: built
synonyms: 
rules: PLY-15
compat: OpenXTalk (the General Music library)
platforms: all
---

# midiNoteNameToNum

The number of a MIDI note by its name: `C4`, middle C, is 60.

## Syntax

```syntax
midiNoteNameToNum(<name>)
```

## Description

A sharp, a flat, or a drum's General MIDI name. -1 if there is no such note.

## Examples

```xtalk
put midiNoteNameToNum("C4") && midiNoteNameToNum("Db4")
put midiNoteNameToNum("Bass Drum 1")
```

```output
60 61
36
```

## Related

[`midiNoteNumToName`](midiNoteNumToName.function.md)
