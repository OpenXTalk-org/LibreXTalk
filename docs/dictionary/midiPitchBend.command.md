---
name: midiPitchBend
type: command
layer: standard library
status: built
synonyms:
rules: MID-4
compat: OpenXTalk (midixt)
platforms: all
---

# midiPitchBend

Bends the pitch of a channel's notes.

## Syntax

```syntax
midiPitchBend <handle>, <channel>, <bend>
```

## Description

`bend` is 0 to 16383; 8192 is no bend. Channels are 1 to 16. Values past what fits are held to it.

## Examples

```xtalk norun
midiPitchBend tPort, 1, 12000
wait 200 milliseconds
midiPitchBend tPort, 1, 8192
```

## Related

[`midiControlChange`](midiControlChange.command.md), [`midiNoteOn`](midiNoteOn.command.md)
