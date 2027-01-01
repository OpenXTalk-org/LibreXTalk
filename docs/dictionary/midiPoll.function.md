---
name: midiPoll
type: function
layer: standard library
status: built
synonyms:
rules: MID-5
compat: OpenXTalk (midixt)
platforms: all
---

# midiPoll

What has come in at a MIDI port since the last time.

## Syntax

```syntax
midiPoll(<handle>)
```

## Description

An array of messages numbered from 1, oldest first; empty when nothing came. Each is an array:

- `kind`: `noteOn`, `noteOff`, `polyAftertouch`, `controlChange`, `programChange`, `channelPressure`, `pitchBend`, `sysex`, `system` (the clock, start, stop, and others), or `other`. A note on with velocity 0 is a `noteOff`.
- `channel`: 1 to 16, or 0 for `sysex` and `system`.
- `data1` and `data2`: the note and its velocity, or the controller and its value; 0 where there is none.
- `value14`: for a pitch bend, 0 to 16383.
- `bytes`: the message itself, as binary data.
- `delta`: the seconds since the message before it.

For a port opened with a callback, messages go there instead. Up to 10,000 wait; then the oldest are dropped.

## Examples

```xtalk norun
put midiPoll(tPort) into tEvents
repeat with i = 1 to the number of elements of tEvents
  put tEvents[i] into tEvent
  put tEvent["kind"] && tEvent["data1"]
end repeat
```

## Related

[`midiOpenInput`](midiOpenInput.function.md), [`midiDecode`](midiDecode.function.md), [`midiIgnoreTypes`](midiIgnoreTypes.command.md)
