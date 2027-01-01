---
name: midiVersion
type: function
layer: standard library
status: built
synonyms:
rules: MID-8
compat: OpenXTalk (midixt)
platforms: all
---

# midiVersion

The version of midixt these MIDI handlers follow.

## Syntax

```syntax
midiVersion()
```

## Description

2. For stacks that ask midixt before they use it.

## Examples

```xtalk norun
put midiVersion()
```

## Related

[`midiOutputPorts`](midiOutputPorts.function.md), [`midiLoadNativeLib`](midiLoadNativeLib.function.md)
