---
name: textAlign
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# textAlign

How a field's text lines up: left, center, or right. Applies to: fields, lines of field text.

## Syntax

```syntax
the textAlign of <object>
set the textAlign of <object> to <value>
```

## Description

A line of a field may have its own, `left`, `center`, `right`, or `justify`: `set the textAlign of line 2 of field "F" to "right"` (PAR-12). It is empty until set, and `the effective textAlign` is then the field's.

## Examples

```xtalk
create field "F"
put the textAlign of field "F"
```

```output
left
```
