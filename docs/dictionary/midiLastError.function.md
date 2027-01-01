---
name: midiLastError
type: function
layer: standard library
status: built
synonyms:
rules: MID-3
compat: OpenXTalk (midixt)
platforms: all
---

# midiLastError

Why the last MIDI handler failed.

## Syntax

```syntax
midiLastError()
```

## Description

Empty when the last one that lists, opens, sends, or polls worked. MIDI handlers don't stop a script: opening gives 0, and this has the reason.

## Examples

```xtalk norun
if midiOpenOutput(0) is 0 then answer midiLastError()
```

## Related

[`midiOpenOutput`](midiOpenOutput.function.md), [`midiOpenInput`](midiOpenInput.function.md)
