---
name: noteOn
type: message
layer: standard library, backend
status: built
synonyms:
rules: PNO-9
compat: OpenXTalk (the Piano Widget)
platforms: all
---

# noteOn

Sent to a [`piano`](piano.object.md) when the person presses a key, with the notes' numbers and their names, each an item list: the key itself first, then the keys its `chordFormula` adds.

## Syntax

```syntax
on noteOn <numbers>, <names>
  <statements>
end noteOn
```

## Description

The numbers are MIDI notes, 60 for middle C; the names are as the piano writes them, as `C4,E4,G4`. Dragging across the keys sends `noteOff` for the last key and `noteOn` for the next. Setting the lit keys from a script sends nothing. The piano makes no sound of its own: a handler plays the notes.

## Examples

```xtalk
on noteOn pNumbers, pNames
  play "harpsichord" (item 1 of pNumbers) & "q"
end noteOn
```

## Related

[`piano`](piano.object.md), [`noteOff`](noteOff.message.md)
