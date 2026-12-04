---
name: formattedHeight
type: property
layer: object model
status: built
synonyms:
rules: MSR-1
compat: LiveCode
platforms: all
---

# formattedHeight

The height a control needs to show all its text. Applies to: buttons, fields. Read-only.

## Syntax

```syntax
the formattedHeight of <object>
```

## Description

A field's is all its lines, as they wrap now. The page or app that draws the text measures it. Under `xt`, where nothing is drawn, it is an estimate.

## Examples

```xtalk
create button "Go"
put the formattedHeight of button "Go"
```

```output
24
```

## Related

[`formattedWidth`](formattedWidth.property.md)
