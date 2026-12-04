---
name: sharedText
type: property
layer: object model
status: built
synonyms:
rules: OBJ-32
compat: HyperCard, LiveCode
platforms: all
---

# sharedText

Whether a background field has the same text on every card. Applies to: fields on a background.

When it is false, each card has its own text in the field, as in HyperCard, and a new card starts with none. `field "Notes" of card 3` is that card's text. Setting it to true shows the current card's text on every card; the others keep their own, and have it again when it is set back to false.

It has no effect on a field that isn't on a background. In a stack saved before this property existed, background fields with text open with it true.

## Syntax

```syntax
the sharedText of <object>
set the sharedText of <object> to <value>
```

## Examples

```xtalk
create background
create field "F" in this background
put the sharedText of field "F"
```

```output
false
```

## Related

[`background`](background.object.md)
