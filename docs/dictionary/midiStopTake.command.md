---
name: midiStopTake
type: command
layer: standard library
status: built
synonyms:
rules: MID-14
compat: libreXTalk
platforms: all
---

# midiStopTake

Stops the take playing to a MIDI port.

## Syntax

```syntax
midiStopTake <handle>
```

## Description

Notes still sounding are ended, and the sustain pedal let up. Does nothing when no take is playing. Closing the port with [`midiClose`](midiClose.command.md) stops it too.

## Examples

```xtalk norun
midiStopTake tPort
```

## Related

[`midiPlayTake`](midiPlayTake.command.md), [`midiTakeIsPlaying`](midiTakeIsPlaying.function.md)
