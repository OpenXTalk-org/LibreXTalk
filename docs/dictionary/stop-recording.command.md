---
name: stop recording
type: command
layer: standard library
status: built
synonyms: 
helpers: xtStopRecording, stopRecording
rules: REC-3
compat: LiveCode, OpenXTalk
platforms: all
---

# stop recording

Ends the recording that `record sound` began, and keeps the sound.

## Syntax

```syntax
stop recording
```

## Description

The file is written, or the audioClip made, before the next line runs. With nothing being recorded it does nothing. If no sound came, `the result` is "nothing was recorded".

## Examples

```xtalk norun
stop recording
put the recording
```

## Related

[`record sound`](record-sound.command.md), [`recording`](recording.property.md)
