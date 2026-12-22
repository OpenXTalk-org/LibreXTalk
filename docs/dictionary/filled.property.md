---
name: filled
type: property
layer: object model
status: built
synonyms: showFill
rules: GRC-16, TL-13
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# filled

Whether a graphic is filled, or whether the paint tools draw filled shapes. Applies to: graphics, and the global setting.

## Syntax

```
set the filled [of <graphic>] to {true | false}
```

## Description

A graphic's `filled` is its [`opaque`](opaque.property.md): setting one sets the other, as in OpenXTalk. It is false for a new graphic. Not yet: graphics are drawn filled when they have a backColor, whatever their filled.

The global `the filled`, with no object, is the paint tools' own setting: shapes drawn with them from then on are filled, or hollow. Changing it doesn't change shapes already painted. In the IDE, the Tools palette's FILLED swatch switches it, as HyperCard's Draw Filled did (TL-13).

## Examples

```xtalk
create graphic "Square"
put the filled of graphic "Square"
set the filled of graphic "Square" to true
put the opaque of graphic "Square"
```

```output
false
true
```

## Related

[`opaque`](opaque.property.md), [`brush`](brush.property.md)
