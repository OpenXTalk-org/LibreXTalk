---
name: midiTakeIsPlaying
type: function
layer: standard library
status: built
synonyms:
rules: MID-14
compat: libreXTalk
platforms: all
---

# midiTakeIsPlaying

Whether a take is playing to a MIDI port.

## Syntax

```syntax
midiTakeIsPlaying(<handle>)
```

## Description

True or false.

## Examples

```xtalk norun
if midiTakeIsPlaying(tPort) then midiStopTake tPort
```

## Related

[`midiPlayTake`](midiPlayTake.command.md), [`midiStopTake`](midiStopTake.command.md)
