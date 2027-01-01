---
name: midiClose
type: command
layer: standard library
status: built
synonyms:
rules: MID-3
compat: OpenXTalk (midixt)
platforms: all
---

# midiClose

Closes a MIDI port.

## Syntax

```syntax
midiClose <handle>
```

## Description

`handle` is what the function that opened it gave. Closing one that isn't open does nothing. Notes still sounding go on: send their note offs first.

## Examples

```xtalk norun
midiClose tPort
```

## Related

[`midiOpenOutput`](midiOpenOutput.function.md), [`midiOpenInput`](midiOpenInput.function.md)
