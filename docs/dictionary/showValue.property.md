---
name: showValue
type: property
layer: object model
status: built
synonyms: 
rules: SCB-5
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# showValue

Whether a `scale` shows its value: under the thumb, or to its right on a vertical one. Applies to: scrollbars.

## Syntax

```syntax
the showValue of <scrollbar>
set the showValue of <scrollbar> to <true or false>
```

## Description

The value follows the thumb as it moves, written by the scrollbar's own `numberFormat` when it has one. Leave the scrollbar about 14 pixels more height (or more width, when it is vertical) for the text. It has no effect on the styles `scrollbar` and `progress`.

## Examples

```xtalk
create scrollbar "Zoom"
set the style of scrollbar "Zoom" to "scale"
set the showValue of scrollbar "Zoom" to true
put the showValue of scrollbar "Zoom"
```

```output
true
```

## Related

[`thumbPosition`](thumbPosition.property.md), [`scrollbar`](scrollbar.object.md)
