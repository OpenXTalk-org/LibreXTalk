---
name: recording
type: property
layer: standard library
status: built
synonyms: 
helpers: xtSetRecording
rules: REC-3
compat: LiveCode, OpenXTalk
platforms: all
---

# recording

Whether sound is being recorded.

## Syntax

```syntax
the recording
set the recording to false
```

## Description

Setting it to false is [`stop recording`](stop-recording.command.md). Setting it to true is an error unless something is being recorded, as it can't say what to record into.

## Examples

```xtalk norun
if the recording then stop recording
```

## Related

[`record sound`](record-sound.command.md), [`stop recording`](stop-recording.command.md)
