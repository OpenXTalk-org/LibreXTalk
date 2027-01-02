---
name: formattedWidth
type: property
layer: object model
status: built
synonyms:
rules: MSR-1, MSR-2, MSR-3
compat: LiveCode
platforms: all
---

# formattedWidth

The width a control needs to show all its text. Applies to: buttons, fields, groups, cards, images. Read-only.

## Syntax

```syntax
the formattedWidth of <object>
```

## Description

A field's is its widest line, as its lines wrap now. The page or app that draws the text measures it. Under `xt`, where nothing is drawn, it is an estimate.

A card's or group's is that of everything visible in it, as in its `formattedRect`.

An image's is its picture's own width, however large it is shown (MSR-3).

## Examples

```xtalk
create button "Go"
put the formattedWidth of button "Go"
```

```output
20
```

## Related

[`formattedHeight`](formattedHeight.property.md)
