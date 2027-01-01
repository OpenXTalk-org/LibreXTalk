---
name: midiStopRecording
type: function
layer: standard library
status: built
synonyms:
rules: MID-11
compat: libreXTalk
platforms: all
---

# midiStopRecording

Ends a take of MIDI and gives it.

## Syntax

```syntax
midiStopRecording(<handle>)
```

## Description

An array of messages numbered from 1, in the order they came. Each has the elements [`midiPoll`](midiPoll.function.md) lists, and two more:

- `time`: the milliseconds since recording started.
- `text`: the message in words, as [`midiEventText`](midiEventText.function.md) gives it.

`delta` is the seconds since the message before, and for the first one since the start. The take is empty if nothing came; if nothing was being recorded, [`midiLastError`](midiLastError.function.md) says so. Make a file of it with [`midiTakeToMIDIData`](midiTakeToMIDIData.function.md).

## Examples

```xtalk norun
put midiStopRecording(tPort) into tTake
repeat with i = 1 to the number of elements of tTake
  put tTake[i] into tEvent
  put tEvent["time"] & tab & tEvent["text"] & return after field "Events"
end repeat
```

## Related

[`midiStartRecording`](midiStartRecording.command.md), [`midiTakeToMIDIData`](midiTakeToMIDIData.function.md), [`midiEventText`](midiEventText.function.md)
