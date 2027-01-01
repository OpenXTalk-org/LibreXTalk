---
name: midiOutputPorts
type: function
layer: standard library
status: built
synonyms:
rules: MID-2
compat: OpenXTalk (midixt)
platforms: all
---

# midiOutputPorts

The MIDI ports messages can be sent to: instruments, and programs that listen.

## Syntax

```syntax
midiOutputPorts()
```

## Description

An array of names, numbered from 1. Ports themselves are numbered from 0, so the first name is port 0 for [`midiOpenOutput`](midiOpenOutput.function.md). Instruments plugged in later are in the list the next time. Empty when there are none.

A web page has the browser's ports: Chrome, Edge, and Firefox ask first, and Safari has none. On Linux, ALSA's library (libasound) is needed; [`midiLastError`](midiLastError.function.md) says when it is missing.

## Examples

```xtalk norun
put midiOutputPorts() into tPorts
repeat with i = 1 to the number of elements of tPorts
  put i - 1 && tPorts[i]
end repeat
```

## Related

[`midiInputPorts`](midiInputPorts.function.md), [`midiOpenOutput`](midiOpenOutput.function.md)
