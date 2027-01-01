---
name: midiDecode
type: function
layer: standard library
status: built
synonyms:
rules: MID-5
compat: OpenXTalk (midixt)
platforms: all
---

# midiDecode

What a MIDI message says.

## Syntax

```syntax
midiDecode(<bytes>)
```

## Description

`bytes` is one message as binary data. Gives an array with the elements [`midiPoll`](midiPoll.function.md) lists; `delta` is 0.

## Examples

```xtalk norun
put midiDecode(binaryEncode("H*", "903C64")) into tEvent
put tEvent["kind"] && tEvent["data1"]
```

## Related

[`midiPoll`](midiPoll.function.md), [`midiSend`](midiSend.command.md)
