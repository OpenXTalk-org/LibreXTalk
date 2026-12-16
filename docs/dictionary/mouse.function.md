---
name: mouse
type: function
layer: engine, backend
status: built
synonyms: 
rules: EVT-2, EVT-16
compat: HyperCard, LiveCode
platforms: all
---

# mouse

Whether the mouse button is `up` or `down`.

## Syntax

```syntax
the mouse
mouse(<button>)
```

## Description

`the mouse` is about the main button. `mouse(3)` asks of the right one, and `mouse(2)` of the middle.

The backend tells the engine where the pointer is as it moves (in a web page, the page does). With no backend, the place is 0,0 and the button is up.

## Examples

```xtalk
put the mouse
```

```output
up
```
