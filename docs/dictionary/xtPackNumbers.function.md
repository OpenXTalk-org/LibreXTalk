---
name: xtPackNumbers
type: function
layer: object model
status: built
synonyms:
rules: PIC-3, HCI-3
compat:
platforms: all
---

# xtPackNumbers

The numbers of the pictures that come with libreXTalk, not in any stack, one a line: its icons, patterns, cursors, or brushes, or its icons for HyperCard stacks (`"hypercard"`). Empty where there are none: the `xt` program has only the HyperCard ones, and a standalone only those its stack names.

## Syntax

```syntax
xtPackNumbers("icon" | "pattern" | "cursor" | "brush" | "hypercard")
```

## Examples

```xtalk
put the number of lines of xtPackNumbers("icon")
```

## Related

[`xtPackPicture`](xtPackPicture.function.md), [`icon`](icon.property.md)
