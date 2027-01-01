---
name: midiOpenVirtualOutput
type: function
layer: standard library
status: built
synonyms:
rules: MID-3
compat: OpenXTalk (midixt)
platforms: all
---

# midiOpenVirtualOutput

Makes a MIDI port of our own, which other programs can listen to.

## Syntax

```syntax
midiOpenVirtualOutput([<name>])
```

## Description

Gives its handle, or 0 when it can't be made. Other programs list it by the name; empty gives "libreXTalk Out". On macOS and Linux: Windows and web pages have no virtual ports.

## Examples

```xtalk norun
put midiOpenVirtualOutput("My Sequencer") into tPort
```

## Related

[`midiOpenVirtualInput`](midiOpenVirtualInput.function.md), [`midiOpenOutput`](midiOpenOutput.function.md), [`midiLastError`](midiLastError.function.md)
