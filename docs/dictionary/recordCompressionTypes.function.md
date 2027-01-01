---
name: recordCompressionTypes
type: function
layer: standard library
status: built
synonyms: 
rules: REC-2
compat: LiveCode, OpenXTalk
platforms: all
---

# recordCompressionTypes

The ways `record sound` can compress a sound.

## Syntax

```syntax
the recordCompressionTypes
recordCompressionTypes()
```

## Description

Only `raw `, which is none (with a space at the end, as its four letters were QuickTime's).

## Examples

```xtalk
put length(recordCompressionTypes())
```

```output
4
```

## Related

[`record sound`](record-sound.command.md), [`recordCompression`](recordCompression.property.md)
