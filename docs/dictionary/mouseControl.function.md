---
name: mouseControl
type: function
layer: engine, backend
status: built
synonyms: mouseStack
rules: EVT-4
compat: LiveCode
platforms: all
---

# mouseControl

The part under the pointer, and the stack it is in.

## Syntax

```syntax
the mouseControl
the mouseStack
```

## Description

`the mouseControl` is a reference to the innermost control (button, field, group, and so on) under the pointer, or empty when the pointer is over a card's empty space or outside every stack. `the mouseStack` is the short name of the stack under the pointer, or empty. The backend reports what is under the pointer as it moves; with no backend both are empty.

## Examples

```xtalk
put "[" & the mouseControl & "][" & the mouseStack & "]"
```

```output
[][]
```
