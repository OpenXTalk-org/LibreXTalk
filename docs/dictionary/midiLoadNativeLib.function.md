---
name: midiLoadNativeLib
type: function
layer: standard library
status: built
synonyms:
rules: MID-8
compat: OpenXTalk (midixt)
platforms: all
---

# midiLoadNativeLib

Kept for stacks written for midixt: there is nothing to load.

## Syntax

```syntax
midiLoadNativeLib(<path>)
```

## Description

Always 1, which is midixt's answer when its library loaded. libreXTalk has the ports itself and doesn't open the file.

## Examples

```xtalk norun
if midiLoadNativeLib(tPath) is 0 then answer midiLoadNativeLibError()
```

## Related

[`midiLoadNativeLibError`](midiLoadNativeLibError.function.md), [`midiVersion`](midiVersion.function.md)
