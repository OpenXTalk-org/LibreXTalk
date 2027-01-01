---
name: midiStartRecording
type: command
layer: standard library
status: built
synonyms:
rules: MID-11
compat: libreXTalk
platforms: all
---

# midiStartRecording

Starts recording what comes in at a MIDI port: a take.

## Syntax

```syntax
midiStartRecording <handle>
```

## Description

The take's clock starts at 0 now, however long the port has been open, and runs until [`midiStopRecording`](midiStopRecording.function.md) gives the take. A callback goes on hearing each message as it comes, and [`midiPoll`](midiPoll.function.md) still collects them, so a stack can show notes while it records. Everything is kept, except what [`midiIgnoreTypes`](midiIgnoreTypes.command.md) leaves out. Starting again begins a new take and forgets the one before; closing the port loses it.

## Examples

```xtalk norun
on mouseDown
  midiStartRecording tPort
end mouseDown
```

## Related

[`midiStopRecording`](midiStopRecording.function.md), [`midiOpenInput`](midiOpenInput.function.md)
