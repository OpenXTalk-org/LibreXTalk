---
name: midiControlChange
type: command
layer: standard library
status: built
synonyms:
rules: MID-4
compat: OpenXTalk (midixt)
platforms: all
---

# midiControlChange

Moves a control of a MIDI instrument, such as its volume.

## Syntax

```syntax
midiControlChange <handle>, <channel>, <controller>, <value>
```

## Description

Both are 0 to 127. Controller 7 is the volume, 1 the modulation wheel, 10 the pan, and 64 the sustain pedal. Channels are 1 to 16. Values past what fits are held to it.

## Examples

```xtalk norun
midiControlChange tPort, 1, 7, 90
```

## Related

[`midiPitchBend`](midiPitchBend.command.md), [`midiChannelPressure`](midiChannelPressure.command.md), [`midiSend`](midiSend.command.md)
