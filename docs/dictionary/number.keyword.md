---
name: number
type: keyword
layer: core syntax, engine, object model
status: built
synonyms:
rules: ARR-5, MNU-11
compat: HyperCard, LiveCode
platforms: all
---

# number

`the number of` chunks in text, objects of a kind, elements of an array, or items of a menu.

## Syntax

```syntax
the number of <chunk>s in <text>
the number of <kind>s [of <object>]
the number of elements in <array>
the number of menuItems of menu <name>
```

## Description

The `the` is optional for chunks.

## Examples

```xtalk
put the number of items in "a,b,c"
create button "A"
create button "B"
put the number of buttons
put the number of elements in [1, 2, 3, 4]
```

```output
3
2
4
```

## Related

[`char`](char.chunk.md), [`array`](array.keyword.md)
