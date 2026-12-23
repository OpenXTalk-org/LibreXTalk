---
name: number
type: keyword
layer: core syntax, engine, object model
status: built
synonyms: num
rules: ARR-5, MNU-11, EXP-11, SYN-4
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

The `the` is optional. `num` is short for `number` where it counts (EXP-11): `the num of lines of x`, `num of cards`. Anywhere else, `num` is an ordinary word.

## Examples

```xtalk
put the number of items in "a,b,c"
create button "A"
create button "B"
put the number of buttons
put the number of elements in [1, 2, 3, 4]
put the num of words of "one two"
```

```output
3
2
4
2
```

## Related

[`char`](char.chunk.md), [`array`](array.keyword.md)
