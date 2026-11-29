---
name: clickLoc
type: function
layer: engine, backend
status: built
synonyms: clickH, clickV
rules: EVT-2
compat: HyperCard, LiveCode
platforms: all
---

# clickLoc

Where the last click was: `x,y` from the top-left corner of the card.

## Syntax

```syntax
the clickLoc
the clickH
the clickV
```

## Description

The backend tells the engine where the pointer is as it moves (in a web page, the page does). With no backend, the place is 0,0 and the button is up. `the clickH` is the x part and `the clickV` the y part.

## Examples

```xtalk
put the clickLoc
```

```output
0,0
```
