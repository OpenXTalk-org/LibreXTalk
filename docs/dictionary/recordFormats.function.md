---
name: recordFormats
type: function
layer: standard library
status: built
synonyms: 
rules: REC-2
compat: LiveCode, OpenXTalk
platforms: all
---

# recordFormats

The kinds of file `record sound` can write.

## Syntax

```syntax
the recordFormats
recordFormats()
```

## Description

Only `wave` for now.

## Examples

```xtalk
put the recordFormats
```

```output
wave
```

## Related

[`record sound`](record-sound.command.md), [`recordFormat`](recordFormat.property.md)
