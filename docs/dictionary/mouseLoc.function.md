---
name: mouseLoc
type: function
layer: engine, backend
status: built
synonyms: mouseH, mouseV
rules: EVT-2
compat: HyperCard, LiveCode
platforms: all
---

# mouseLoc

Where the pointer is: `x,y` from the top-left corner of the card.

## Syntax

```syntax
the mouseLoc
the mouseH
the mouseV
```

## Description

The backend tells the engine where the pointer is as it moves (in a web page, the page does). With no backend, the place is 0,0 and the button is up. `the mouseH` is the x part and `the mouseV` the y part.

## Examples

```xtalk
put the mouseLoc
```

```output
0,0
```
