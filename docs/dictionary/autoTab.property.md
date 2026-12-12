---
name: autoTab
type: property
layer: object model, backend
status: built
synonyms: 
rules: FLP-3
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# autoTab

Whether Return on a field's last line goes on to the next field, as Tab does. Applies to: unlocked fields (false at first).

## Syntax

```syntax
set the autoTab of <object> to <value>
get the autoTab of <object>
```

## Description

With it true, pressing Return while the insertion point is on the field's last line moves to the next field Tab would reach, instead of starting a new line. HyperCard 2 has the same property.

## Examples

```xtalk
create stack "Try autoTab"
go stack "Try autoTab"
create field "One"
set the autoTab of field "One" to true
put the autoTab of field "One"
```

```output
true
```

## Related

[`traversalOn`](traversalOn.property.md)
