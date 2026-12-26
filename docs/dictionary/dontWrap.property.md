---
name: dontWrap
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# dontWrap

Whether long lines stay on one line instead of wrapping. Applies to: fields.

## Syntax

```syntax
the dontWrap of <object>
set the dontWrap of <object> to <value>
```

## Description

A line of a field may have its own (PAR-12): `set the dontWrap of line 2 of field "F" to true` keeps that line on one row, and false wraps it in a field that doesn't wrap. It is empty until set.

## Examples

```xtalk
create field "F"
put the dontWrap of field "F"
```

```output
false
```
