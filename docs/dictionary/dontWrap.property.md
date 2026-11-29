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

## Examples

```xtalk
create field "F"
put the dontWrap of field "F"
```

```output
false
```
