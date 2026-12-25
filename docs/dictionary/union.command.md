---
name: union
type: command
layer: core syntax, engine
status: built
synonyms:
rules: ARR-21
compat: LiveCode, OpenXTalk
platforms: all
---

# union

Adds to an array the elements of another whose keys it doesn't have.

## Syntax

```syntax
union <array> with <array> [recursively] [into <container>]
```

## Description

Only the keys matter: an element of the first array always keeps its own value. With `into`, the result goes into that container and the first array is left as it was. It is a command only when `with` follows the array, so a handler of this name still works. With `recursively`, arrays that both have under the same key are combined in the same way.

## Examples

```xtalk
put 1 into tA["x"]
put 2 into tA["y"]
put 8 into tB["y"]
put 9 into tB["z"]
union tA with tB
put the keys of tA into tKeys
sort tKeys
put tKeys
```

```output
x
y
z
```

## Related

[`intersect`](intersect.command.md), [`difference`](difference.command.md), [`symmetric difference`](symmetric-difference.command.md), [`keys`](keys.function.md)
