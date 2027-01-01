---
name: midiInputPorts
type: function
layer: standard library
status: built
synonyms:
rules: MID-2
compat: OpenXTalk (midixt)
platforms: all
---

# midiInputPorts

The MIDI ports messages come from: keyboards, controllers, and other programs.

## Syntax

```syntax
midiInputPorts()
```

## Description

An array of names, numbered from 1, as [`midiOutputPorts`](midiOutputPorts.function.md) gives. The first name is port 0 for [`midiOpenInput`](midiOpenInput.function.md).

## Examples

```xtalk norun
put midiInputPorts() into tPorts
put tPorts[1]
```

## Related

[`midiOutputPorts`](midiOutputPorts.function.md), [`midiOpenInput`](midiOpenInput.function.md)
