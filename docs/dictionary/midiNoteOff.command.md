---
name: midiNoteOff
type: command
layer: standard library
status: built
synonyms:
rules: MID-4
compat: OpenXTalk (midixt)
platforms: all
---

# midiNoteOff

Ends a note on a MIDI instrument.

## Syntax

```syntax
midiNoteOff <handle>, <channel>, <note>, <velocity>
```

## Description

`velocity` is how fast the key is let go, 0 to 127; 64 when it doesn't matter. Channels are 1 to 16. Values past what fits are held to it.

## Examples

```xtalk norun
midiNoteOff tPort, 1, 60, 64
```

## Related

[`midiNoteOn`](midiNoteOn.command.md)
