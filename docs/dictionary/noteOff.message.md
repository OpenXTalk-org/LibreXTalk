---
name: noteOff
type: message
layer: standard library, backend
status: built
synonyms:
rules: PNO-9
compat: OpenXTalk (the Piano Widget)
platforms: all
---

# noteOff

Sent to a [`piano`](piano.object.md) when the person lets go of a key, with the notes' numbers and their names, each an item list: the key itself first, then the keys its `chordFormula` adds.

## Syntax

```syntax
on noteOff <numbers>, <names>
  <statements>
end noteOff
```

## Description

The numbers are MIDI notes, 60 for middle C; the names are as the piano writes them, as `C4,E4,G4`. Dragging across the keys sends `noteOff` for the last key and `noteOn` for the next. Setting the lit keys from a script sends nothing. The piano makes no sound of its own: a handler plays the notes.

## Examples

```xtalk
on noteOff pNumbers, pNames
  play stop
end noteOff
```

## Related

[`piano`](piano.object.md), [`noteOn`](noteOn.message.md)
