---
name: filled
type: property
layer: object model
status: built
synonyms: showFill
rules: GRC-16, TL-13, SCB-7
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# filled

Whether a graphic is filled, a slider has a colored fill, or whether the paint tools draw filled shapes. Applies to: graphics, scrollbars, and the global setting.

## Syntax

```
set the filled [of {<graphic> | <scrollbar>}] to {true | false}
```

## Description

A graphic's `filled` is its [`opaque`](opaque.property.md): setting one sets the other, as in OpenXTalk. It is false for a new graphic. Not yet: graphics are drawn filled when they have a backColor, whatever their filled.

Of a scrollbar whose `style` is `scale`, it is whether its track is colored up to the thumb: from the left, or from the bottom when it is vertical (SCB-7). It is true at first. A progress bar is always filled, growing from the bottom when it is vertical. The color is the system's, or the scrollbar's [`hiliteColor`](hiliteColor.property.md) when set.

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
