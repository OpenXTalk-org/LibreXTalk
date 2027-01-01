---
name: midiPlayTake
type: command
layer: standard library
status: built
synonyms:
rules: MID-14
compat: libreXTalk
platforms: all
---

# midiPlayTake

Plays a take to a MIDI port, in time.

## Syntax

```syntax
midiPlayTake <handle>, <take> [, <callback>]
```

## Description

`take` is what [`midiStopRecording`](midiStopRecording.function.md) or [`midiTakeFromMIDIData`](midiTakeFromMIDIData.function.md) gives, or one a script made: each message needs its `time`, in milliseconds from the start, and what [`midiTakeToMIDIData`](midiTakeToMIDIData.function.md) lists.

The script goes on at once while it plays, and a busy script doesn't upset its time. With `callback`, the name of a handler, the object whose script this is is sent `<callback> pPort` when the take comes to its end, but not when it is stopped. A take already playing to the port is stopped first; another port can play its own. Other messages can be sent to the port meanwhile.

## Examples

```xtalk norun
on mouseUp
  put url "binfile:~/Desktop/Take 1.mid" into tData
  midiPlayTake tPort, midiTakeFromMIDIData(tData), "takeDone"
end mouseUp

on takeDone pPort
  set the hilite of button "Play" to false
end takeDone
```

## Related

[`midiStopTake`](midiStopTake.command.md), [`midiTakeIsPlaying`](midiTakeIsPlaying.function.md), [`midiTakeFromMIDIData`](midiTakeFromMIDIData.function.md)
