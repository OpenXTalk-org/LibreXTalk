---
name: midiPanic
type: command
layer: standard library
status: built
synonyms:
rules: MID-16
compat: libreXTalk
platforms: all
---

# midiPanic

Silences stuck notes.

## Syntax

```syntax
midiPanic [<handle>]
```

## Description

With a port's handle, only on that port; with none, on every output port a script has open. A take playing there is stopped. Every channel is told to let the sustain pedal up, stop all sound, reset its controllers, and end all notes; and as many instruments don't heed that, each note of every channel that [`midiNoteOn`](midiNoteOn.command.md) or [`midiSend`](midiSend.command.md) played on is ended by itself too. What `play` plays isn't sent to a port: [`play stop`](play.command.md) ends it.

## Examples

```xtalk norun
on mouseUp
  midiPanic
end mouseUp
```

## Related

[`midiStopTake`](midiStopTake.command.md), [`midiNoteOff`](midiNoteOff.command.md), [`midiClose`](midiClose.command.md)
