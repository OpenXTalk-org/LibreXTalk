---
name: threeDHilite
type: property
layer: object model, backend
status: built
synonyms:
rules: LFD-6
compat: LiveCode, OpenXTalk
platforms: all
---

# threeDHilite

Whether a list field shows its chosen lines with a sunken edge in place of a colored bar. Applies to: fields (false at first).

## Syntax

```syntax
set the threeDHilite of <field> to true | false
get the threeDHilite of <field>
```

## Description

The edge is in the field's `bottomColor` and `topColor` where they are set. It has no effect unless the field's `listBehavior` and `lockText` are true.

## Examples

```xtalk
create field "List"
set the threeDHilite of field "List" to true
put the threeDHilite of field "List"
```

```output
true
```

## Related

[`listBehavior`](listBehavior.property.md)
