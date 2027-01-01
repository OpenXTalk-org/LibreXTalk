---
name: recordSampleSize
type: property
layer: standard library
status: built
synonyms: 
rules: REC-2
compat: LiveCode, OpenXTalk
platforms: all
---

# recordSampleSize

How many bits each sample of a recording has.

## Syntax

```syntax
the recordSampleSize
set the recordSampleSize to {8 | 16}
```

## Description

8 to start, as in OpenXTalk; 16 has much less noise, and is better for music.

## Examples

```xtalk
set the recordSampleSize to 16
put the recordSampleSize
```

```output
16
```

## Related

[`record sound`](record-sound.command.md), [`answer record`](answer-record.command.md)
