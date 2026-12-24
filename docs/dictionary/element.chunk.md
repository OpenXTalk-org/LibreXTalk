---
name: element
type: chunk
layer: engine
status: built
synonyms: elements
rules: ARR-17, ARR-18
compat: xTalk Builder
platforms: all
---

# element

An element of a list by its position: the first, the second, the last.

## Syntax

```syntax
element <n> of <array>
elements <n> to <m> of <array>
<ordinal> element of <array>
put <value> into | before | after element <n> of <variable>
delete element <n> of <variable>
put <value> into | before | after <chunk> of element <n> of <variable>
delete <chunk> of element <n> of <variable>
the number of elements in <array>
```

## Description

Positions count from 1, and negative ones from the end: `element -1` is the last. In a list (keys 1 to N) element 3 is the one with key 3; in any other array it is the third added (ARR-14). As for chunks, reading a position that isn't there gives empty, and `elements 2 to 4` gives a list.

Putting into a position past the end adds empty elements up to it, as SenseTalk does; `before` and `after` insert, and `delete` removes, renumbering the rest of a list. `put x after element -1 of tList` adds to the end, even of an empty list. A variable that is empty or was never set starts a list. In an array that isn't a list, you can replace or delete an element, but not insert one: it would have no key.

A chunk of an element can be changed too, as a chunk of a variable can (ARR-18): `put "X" into char 2 of element 3 of tList`, `delete word 1 of element 2 of tList`.

Elements are in arrays: `element 1 of "a,b"` is empty, and putting into an element of text is an error (use [`item`](item.chunk.md) or [`line`](line.chunk.md) for text). Changing an element of a list in a variable changes it where it is, so building a list one element at a time takes no longer than with `tList[i]`.

The forms follow xTalk Builder's `element <n> of <list>`, with the positions and ordinals of the other chunks. Without `of` after it, `element` is an ordinary word, as in `repeat for each element`.

## Examples

```xtalk
put ["red", "green", "blue"] into tColors
put element 2 of tColors
put the last element of tColors
put "violet" after element -1 of tColors
delete element 1 of tColors
put element 1 of tColors && the number of elements in tColors
put "G" into char 1 of element 1 of tColors
put element 1 of tColors
```

```output
green
blue
green 3
Green
```

## Related

[`array`](array.keyword.md), [`is a`](is-a.operator.md), [`keys`](keys.function.md), [`item`](item.chunk.md)
