---
name: recordRate
type: property
layer: standard library
status: built
synonyms: 
rules: REC-2
compat: LiveCode, OpenXTalk
platforms: all
---

# recordRate

How often a sound is measured while it is recorded, in kHz.

## Syntax

```syntax
the recordRate
set the recordRate to <thousands of samples a second>
```

## Description

22.05 to start. 44.1 is a CD's rate, good for music; speech needs less. A recorder that can't use the rate takes the nearest it can.

## Examples

```xtalk
set the recordRate to 44.1
put the recordRate
```

```output
44.1
```

## Related

[`record sound`](record-sound.command.md), [`answer record`](answer-record.command.md)
