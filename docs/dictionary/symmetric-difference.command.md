---
name: symmetric difference
type: command
layer: core syntax, engine
status: built
synonyms:
rules: ARR-21
compat: LiveCode, OpenXTalk
platforms: all
---

# symmetric difference

Leaves an array with the elements whose keys are in only one of two arrays, from both.

## Syntax

```syntax
symmetric difference <array> with <array> [into <container>]
```

## Description

Only the keys matter: an element of the first array always keeps its own value. With `into`, the result goes into that container and the first array is left as it was. It is a command only when `with` follows the array, so a handler of this name still works.

## Examples

```xtalk
put 1 into tA["x"]
put 2 into tA["y"]
put 8 into tB["y"]
put 9 into tB["z"]
symmetric difference tA with tB
put the keys of tA into tKeys
sort tKeys
put tKeys
```

```output
x
z
```

## Related

[`union`](union.command.md), [`intersect`](intersect.command.md), [`difference`](difference.command.md), [`keys`](keys.function.md)
