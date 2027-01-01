---
name: midiOpenOutput
type: function
layer: standard library
status: built
synonyms:
rules: MID-2, MID-3
compat: OpenXTalk (midixt)
platforms: all
---

# midiOpenOutput

Opens a MIDI port to send to.

## Syntax

```syntax
midiOpenOutput(<number> | <name>)
```

## Description

Gives the open port's handle, a number the other MIDI handlers take, or 0 when it can't be opened; then [`midiLastError`](midiLastError.function.md) says why. Ports are numbered from 0, in the order of [`midiOutputPorts`](midiOutputPorts.function.md). libreXTalk also takes a port's name. Close it with [`midiClose`](midiClose.command.md).

## Examples

```xtalk norun
put midiOpenOutput(0) into tPort
if tPort is 0 then
  answer midiLastError()
else
  midiNoteOn tPort, 1, 60, 100
  wait 500 milliseconds
  midiNoteOff tPort, 1, 60, 64
  midiClose tPort
end if
```

## Related

[`midiOutputPorts`](midiOutputPorts.function.md), [`midiNoteOn`](midiNoteOn.command.md), [`midiOpenVirtualOutput`](midiOpenVirtualOutput.function.md)
