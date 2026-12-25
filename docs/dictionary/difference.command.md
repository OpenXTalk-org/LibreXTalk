---
name: difference
type: command
layer: core syntax, engine
status: built
synonyms:
rules: ARR-21
compat: LiveCode, OpenXTalk
platforms: all
---

# difference

Removes from an array the elements whose keys another array has.

## Syntax

```syntax
difference <array> with <array> [into <container>]
```

## Description

Only the keys matter: an element of the first array always keeps its own value. With `into`, the result goes into that container and the first array is left as it was. It is a command only when `with` follows the array, so a handler of this name still works.

## Examples

```xtalk
put 1 into tA["x"]
put 2 into tA["y"]
put 8 into tB["y"]
put 9 into tB["z"]
difference tA with tB
put the keys of tA into tKeys
sort tKeys
put tKeys
```

```output
x
```

## Related

[`union`](union.command.md), [`intersect`](intersect.command.md), [`symmetric difference`](symmetric-difference.command.md), [`keys`](keys.function.md)
