---
name: rect
type: property
layer: object model
status: built
synonyms: rectangle
rules: SYN-4
compat: HyperCard, LiveCode
platforms: all
---

# rect

The rectangle `left,top,right,bottom`. Applies to: stacks, controls, and cards (read-only).

## Syntax

```syntax
the rect of <object>
set the rect of <object> to <value>
```

## Description

A stack's rect is its card area, in screen coordinates.

## Examples

```xtalk
create button "B"
set the rect of button "B" to "10,20,110,50"
put the width of button "B"
```

```output
100
```

## Related

[`loc`](loc.property.md)
