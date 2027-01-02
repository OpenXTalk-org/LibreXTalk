---
name: round
type: function
layer: engine
status: built
synonyms:
rules: NUM-16
compat: HyperCard, LiveCode
platforms: all
---

# round

A number rounded to the nearest whole number, or to some decimal places.

## Syntax

```syntax
round(<number> [, <places>])
```

## Description

`places` is how many decimals to keep: `round(3.14159, 2)` is 3.14. Left out, it is 0. Below 0 it rounds to tens (`-1`), hundreds (`-2`), and so on (NUM-16).

A half rounds away from 0: `round(2.5)` is 3 and `round(-2.5)` is -3.

## Examples

```xtalk
put round(3.7)
```

```output
4
```
