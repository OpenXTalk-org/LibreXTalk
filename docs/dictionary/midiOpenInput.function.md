---
name: midiOpenInput
type: function
layer: standard library
status: built
synonyms:
helpers: xtMidiArrived
rules: MID-2, MID-3, MID-6
compat: OpenXTalk (midixt)
platforms: all
---

# midiOpenInput

Opens a MIDI port to hear from.

## Syntax

```syntax
midiOpenInput(<number> | <name> [, <callback>])
```

## Description

Gives the open port's handle, or 0 when it can't be opened; then [`midiLastError`](midiLastError.function.md) says why.

With `callback`, the name of a handler, each message that arrives is sent to the object whose script opened the port, as `<callback> pPort, pEvent`, in order; `pEvent` is an array as [`midiPoll`](midiPoll.function.md) describes. This is libreXTalk's own addition. Messages are sent when no other handler is running, or during `wait ... with messages`. Without a callback, they wait until `midiPoll` collects them.

## Examples

```xtalk norun
on mouseUp
  put midiOpenInput(0, "gotMIDI") into tPort
  if tPort is 0 then answer midiLastError()
end mouseUp

on gotMIDI pPort, pEvent
  if pEvent["kind"] is "noteOn" then put "Note" && pEvent["data1"] into field "Heard"
end gotMIDI
```

## Related

[`midiInputPorts`](midiInputPorts.function.md), [`midiPoll`](midiPoll.function.md), [`midiIgnoreTypes`](midiIgnoreTypes.command.md), [`midiOpenVirtualInput`](midiOpenVirtualInput.function.md)
