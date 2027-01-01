---
name: answer record
type: command
layer: standard library
status: built
synonyms: 
helpers: xtAnswerRecord
rules: REC-7
compat: LiveCode, OpenXTalk
platforms: all
---

# answer record

Lets the person choose how sound is recorded.

## Syntax

```syntax
answer record
```

## Description

The choices are Voice (22.05 kHz, 8-bit, mono), Music (44.1 kHz, 16-bit, mono), and Stereo (44.1 kHz, 16-bit, stereo). The choice sets `the recordRate`, `the recordSampleSize`, and `the recordChannels`. Cancelled, it changes nothing and `the result` is "Cancel".

## Examples

```xtalk norun
answer record
if the result is not "Cancel" then record sound "Take 1"
```

## Related

[`record sound`](record-sound.command.md)
