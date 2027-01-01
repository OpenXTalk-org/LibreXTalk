---
name: midiIgnoreTypes
type: command
layer: standard library
status: built
synonyms:
rules: MID-7
compat: OpenXTalk (midixt)
platforms: all
---

# midiIgnoreTypes

Which messages a MIDI input leaves out.

## Syntax

```syntax
midiIgnoreTypes <handle>, <sysEx>, <time>, <sensing>
```

## Description

Each is true or false: system exclusive messages; the clock and time code, which come 24 times a beat or more; and active sensing, which some keyboards send three times a second. All three are left out until this says otherwise.

## Examples

```xtalk norun
-- take system exclusive messages too
midiIgnoreTypes tPort, false, true, true
```

## Related

[`midiOpenInput`](midiOpenInput.function.md), [`midiPoll`](midiPoll.function.md)
