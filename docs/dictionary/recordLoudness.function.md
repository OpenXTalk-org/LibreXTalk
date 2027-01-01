---
name: recordLoudness
type: function
layer: standard library
status: built
synonyms: 
rules: REC-5
compat: LiveCode, OpenXTalk
platforms: all
---

# recordLoudness

How loud the sound being recorded is now.

## Syntax

```syntax
the recordLoudness
recordLoudness()
```

## Description

From 0 for silence to 100 for the loudest there can be; 0 when nothing is being recorded.

## Examples

```xtalk norun
record sound "Take 1"
repeat while the recording
  set the thumbPosition of scrollbar "Level" to the recordLoudness
  wait 50 milliseconds with messages
end repeat
```

## Related

[`record sound`](record-sound.command.md), [`recording`](recording.property.md)
