---
name: recordChannels
type: property
layer: standard library
status: built
synonyms: 
rules: REC-2
compat: LiveCode, OpenXTalk
platforms: all
---

# recordChannels

Whether sound is recorded in mono or stereo.

## Syntax

```syntax
the recordChannels
set the recordChannels to {1 | 2}
```

## Description

1, mono, to start; 2 is stereo.

## Examples

```xtalk
set the recordChannels to 2
put the recordChannels
```

```output
2
```

## Related

[`record sound`](record-sound.command.md), [`answer record`](answer-record.command.md)
