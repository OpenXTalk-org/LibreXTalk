---
name: antialiased
type: property
layer: object model
status: built
synonyms:
rules: GRC-34
compat: LiveCode, OpenXTalk
platforms: all
---

# antialiased

Whether a graphic's edges are smooth.

## Syntax

```syntax
the antialiased of <graphic>
set the antialiased of <graphic> to {true | false}
```

## Description

True at first. When false, slanted and round edges are drawn in whole pixels, as on an old computer. Applies to: graphics. Each browser chooses the pixels its own way, so they may differ a little between them.

## Examples

```xtalk
create graphic "Ball"
set the style of graphic "Ball" to "oval"
set the antialiased of graphic "Ball" to false
put the antialiased of graphic "Ball"
```

```output
false
```

## Related

[`lineSize`](lineSize.property.md), [`style`](style.property.md)
