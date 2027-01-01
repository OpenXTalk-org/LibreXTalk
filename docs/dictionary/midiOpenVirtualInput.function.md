---
name: midiOpenVirtualInput
type: function
layer: standard library
status: built
synonyms:
rules: MID-3, MID-6
compat: OpenXTalk (midixt)
platforms: all
---

# midiOpenVirtualInput

Makes a MIDI port of our own, which other programs can send to.

## Syntax

```syntax
midiOpenVirtualInput([<name> [, <callback>]])
```

## Description

Gives its handle, or 0 when it can't be made. Other programs list it by the name; empty gives "libreXTalk In". The callback is as for [`midiOpenInput`](midiOpenInput.function.md). On macOS and Linux: Windows and web pages have no virtual ports.

## Examples

```xtalk norun
put midiOpenVirtualInput("My Stack", "gotMIDI") into tPort
```

## Related

[`midiOpenInput`](midiOpenInput.function.md), [`midiOpenVirtualOutput`](midiOpenVirtualOutput.function.md), [`midiPoll`](midiPoll.function.md)
