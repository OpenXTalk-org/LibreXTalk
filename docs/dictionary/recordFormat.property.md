---
name: recordFormat
type: property
layer: standard library
status: partial
synonyms: 
rules: REC-2
compat: LiveCode, OpenXTalk
platforms: all
---

# recordFormat

The kind of file `record sound` writes.

## Syntax

```syntax
the recordFormat
set the recordFormat to <format>
```

## Description

`wave` to start. It can be set to anything, so that older stacks run, but sound is always recorded as `wave`; the host is told when another was asked for.

## Examples

```xtalk
put the recordFormat
```

```output
wave
```

## Related

[`record sound`](record-sound.command.md), [`answer record`](answer-record.command.md)
