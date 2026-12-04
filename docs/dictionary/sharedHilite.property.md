---
name: sharedHilite
type: property
layer: object model
status: built
synonyms:
rules: OBJ-32
compat: HyperCard, LiveCode
platforms: all
---

# sharedHilite

Whether a background button has the same hilite on every card. Applies to: buttons on a background.

Set it to false for a checkbox or radio button that each card sets for itself. It has no effect on a button that isn't on a background.

## Syntax

```syntax
the sharedHilite of <object>
set the sharedHilite of <object> to <value>
```

## Examples

```xtalk
create background
create button "B" in this background
put the sharedHilite of button "B"
```

```output
true
```

## Related

[`background`](background.object.md)
