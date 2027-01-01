---
name: midiNoteOn
type: command
layer: standard library
status: built
synonyms:
rules: MID-4
compat: OpenXTalk (midixt)
platforms: all
---

# midiNoteOn

Starts a note on a MIDI instrument.

## Syntax

```syntax
midiNoteOn <handle>, <channel>, <note>, <velocity>
```

## Description

`note` is 0 to 127, 60 being middle C, and `velocity` how hard it is struck, 1 to 127; 0 ends the note. It sounds until [`midiNoteOff`](midiNoteOff.command.md). Channels are 1 to 16. Values past what fits are held to it.

## Examples

```xtalk norun
midiNoteOn tPort, 1, 60, 100
wait 500 milliseconds
midiNoteOff tPort, 1, 60, 64
```

## Related

[`midiNoteOff`](midiNoteOff.command.md), [`midiProgramChange`](midiProgramChange.command.md), [`midiOpenOutput`](midiOpenOutput.function.md)
