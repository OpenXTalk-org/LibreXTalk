---
name: mouse
type: function
layer: engine, backend
status: built
synonyms: 
rules: EVT-2
compat: HyperCard, LiveCode
platforms: all
---

# mouse

Whether the mouse button is `up` or `down`.

## Syntax

```syntax
the mouse
```

## Description

The backend tells the engine where the pointer is as it moves (in a web page, the page does). With no backend, the place is 0,0 and the button is up.

## Examples

```xtalk
put the mouse
```

```output
up
```
