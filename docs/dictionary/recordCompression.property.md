---
name: recordCompression
type: property
layer: standard library
status: partial
synonyms: 
rules: REC-2
compat: LiveCode, OpenXTalk
platforms: all
---

# recordCompression

How a recorded sound is compressed.

## Syntax

```syntax
the recordCompression
set the recordCompression to <four letters>
```

## Description

`raw ` to start, which is none. It is kept for older stacks: sound is always recorded without compression.

## Examples

```xtalk
set the recordCompression to "MAC6"
put the recordCompression
```

```output
MAC6
```

## Related

[`record sound`](record-sound.command.md), [`answer record`](answer-record.command.md)
