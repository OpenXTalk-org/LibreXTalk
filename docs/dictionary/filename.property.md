---
name: filename
type: property
layer: object model
status: built
synonyms:
rules: SFM-6, IMG-22
compat: HyperCard, LiveCode
platforms: all
---

# filename

A stack's file (set by save and open, not saved in the file), or an image's file to show. Applies to: stacks, images.

An image's file can be any picture the page shows, and a QuickDraw picture (`.pict` or `.pct`), which the page fetches and shows as PNG; a page opened from disk can't fetch one, so [`import`](import.command.md) it there.

## Syntax

```syntax
the filename of <object>
set the filename of <object> to <value>
```

## Examples

```xtalk
create image "I"
set the filename of image "I" to "logo.png"
put the filename of image "I"
```

```output
logo.png
```
