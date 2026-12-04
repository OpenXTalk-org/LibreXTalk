---
name: formattedWidth
type: property
layer: object model
status: built
synonyms:
rules: MSR-1
compat: LiveCode
platforms: all
---

# formattedWidth

The width a control needs to show all its text. Applies to: buttons, fields. Read-only.

## Syntax

```syntax
the formattedWidth of <object>
```

## Description

A field's is its widest line, as its lines wrap now. The page or app that draws the text measures it. Under `xt`, where nothing is drawn, it is an estimate.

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
