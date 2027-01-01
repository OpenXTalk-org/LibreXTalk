---
name: midiEventText
type: function
layer: standard library
status: built
synonyms:
rules: MID-12
compat: libreXTalk
platforms: all
---

# midiEventText

A MIDI message in words.

## Syntax

```syntax
midiEventText(<event>)
```

## Description

`event` is an array, as [`midiPoll`](midiPoll.function.md), [`midiDecode`](midiDecode.function.md), and a callback give. Notes have their names, 60 being `C4`; a pitch bend is from -8192 to 8191, 0 being none.

## Examples

```xtalk
put midiEventText(midiDecode(binaryEncode("H*", "903C64")))
put midiEventText(midiDecode(binaryEncode("H*", "B0407F")))
```

```output
noteOn C4 velocity 100 channel 1
controlChange 64 (sustain) value 127 channel 1
```

## Related

[`midiDecode`](midiDecode.function.md), [`midiStopRecording`](midiStopRecording.function.md), [`midiNoteNumToName`](midiNoteNumToName.function.md)
