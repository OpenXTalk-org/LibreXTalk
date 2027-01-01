---
name: midiChannelPressure
type: command
layer: standard library
status: built
synonyms:
rules: MID-4
compat: OpenXTalk (midixt)
platforms: all
---

# midiChannelPressure

Presses all the keys of a channel, after they are struck.

## Syntax

```syntax
midiChannelPressure <handle>, <channel>, <pressure>
```

## Description

`pressure` is 0 to 127. Channels are 1 to 16. Values past what fits are held to it.

## Examples

```xtalk norun
midiChannelPressure tPort, 1, 80
```

## Related

[`midiControlChange`](midiControlChange.command.md), [`midiPitchBend`](midiPitchBend.command.md)
