---
name: midiSend
type: command
layer: standard library
status: built
synonyms:
rules: MID-4
compat: OpenXTalk (midixt)
platforms: all
---

# midiSend

Sends any MIDI message.

## Syntax

```syntax
midiSend <handle>, <bytes>
```

## Description

`bytes` is binary data: one whole message, or a whole system exclusive message, from F0 to F7. After a failure, [`midiLastError`](midiLastError.function.md) says why.

## Examples

```xtalk norun
-- all notes off, on channel 1
midiSend tPort, numToByte(176) & numToByte(123) & numToByte(0)
```

## Related

[`midiNoteOn`](midiNoteOn.command.md), [`midiControlChange`](midiControlChange.command.md), [`midiDecode`](midiDecode.function.md)
