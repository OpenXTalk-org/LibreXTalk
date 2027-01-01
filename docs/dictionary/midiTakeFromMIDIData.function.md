---
name: midiTakeFromMIDIData
type: function
layer: standard library
status: built
synonyms:
rules: MID-15
compat: libreXTalk
platforms: all
---

# midiTakeFromMIDIData

A MIDI file's data as a take.

## Syntax

```syntax
midiTakeFromMIDIData(<data>)
```

## Description

Gives a take as [`midiStopRecording`](midiStopRecording.function.md) does: an array of messages, each with its `time` in milliseconds and its `text`. The tempos in the file are worked into the times, and all its tracks are together in one take. Its titles, lyrics, key, and bars are left out.

A file that breaks off gives what there is of it. What isn't a MIDI file is an error.

## Examples

```xtalk norun
put url "binfile:~/Desktop/Song.mid" into tData
put midiTakeFromMIDIData(tData) into tTake
put the number of elements of tTake
```

## Related

[`midiTakeToMIDIData`](midiTakeToMIDIData.function.md), [`midiPlayTake`](midiPlayTake.command.md), [`midiStopRecording`](midiStopRecording.function.md)
