---
name: midiTakeToMIDIData
type: function
layer: standard library
status: built
synonyms:
rules: MID-13
compat: libreXTalk
platforms: all
---

# midiTakeToMIDIData

A take of MIDI as the data of a MIDI file.

## Syntax

```syntax
midiTakeToMIDIData(<take> [, <tempo> [, <from first>]])
```

## Description

`take` is what [`midiStopRecording`](midiStopRecording.function.md) gives. A script may change its elements first, or make a take itself: each message needs `time`, `kind`, `channel`, and its data, and for `sysex` its `bytes`. They are put in the order of their times.

`tempo`, in beats a minute, is 120 if none is given. It says where the bars are for a program that shows them; the notes stay where they were played, to the millisecond, whatever it is. It is rounded so that a beat is a whole number of milliseconds. With `from first` true, the file starts at the first message; otherwise the wait before it is kept.

The clock, start, and stop aren't put in files.

## Examples

```xtalk norun
put midiTakeToMIDIData(tTake, 96) into url "binfile:~/Desktop/Take 1.mid"
```

## Related

[`midiStopRecording`](midiStopRecording.function.md), [`midiStartRecording`](midiStartRecording.command.md), [`playSentenceToMIDIData`](playSentenceToMIDIData.function.md)
