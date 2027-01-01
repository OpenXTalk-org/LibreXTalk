---
name: midiProgramChange
type: command
layer: standard library
status: built
synonyms:
rules: MID-4
compat: OpenXTalk (midixt)
platforms: all
---

# midiProgramChange

Chooses a MIDI instrument's sound.

## Syntax

```syntax
midiProgramChange <handle>, <channel>, <program>
```

## Description

`program` is 0 to 127; many instruments show it as 1 to 128. In General MIDI, 0 is a grand piano. Channels are 1 to 16. Values past what fits are held to it.

## Examples

```xtalk norun
midiProgramChange tPort, 1, 40
```

## Related

[`midiNoteOn`](midiNoteOn.command.md), [`midiControlChange`](midiControlChange.command.md)
