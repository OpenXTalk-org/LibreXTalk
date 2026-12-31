---
name: xtPackNumbers
type: function
layer: object model
status: built
synonyms:
rules: PIC-3
compat:
platforms: all
---

# xtPackNumbers

The numbers of the pictures that come with libreXTalk, not in any stack, one a line: its icons, patterns, cursors, or brushes. Empty where there are none, as in the `xt` program, or in a standalone whose stack names none.

## Syntax

```syntax
xtPackNumbers("icon" | "pattern" | "cursor" | "brush")
```

## Examples

```xtalk
put the number of lines of xtPackNumbers("icon")
```

## Related

[`xtPackPicture`](xtPackPicture.function.md), [`icon`](icon.property.md)
