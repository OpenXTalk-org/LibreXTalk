---
name: array
type: keyword
layer: core syntax, engine
status: built
synonyms:
rules: VAL-10 to VAL-14, ARR-1 to ARR-9, ARR-14, ARR-15, ARR-17
compat: LiveCode 10
platforms: all
---

# array

Arrays: values that map keys to values, written as literals and read with subscripts.

## Syntax

```syntax
{<key>: <value>, ...}
[<value>, <value>, ...]
<variable>[<key>][<key>]...
```

## Description

A list literal `[...]` makes keys 1, 2, 3 and is a **sequence**; a literal `{...}` is a **dictionary**, even with keys 1, 2, 3 (ARR-15, LiveCode 11's kinds of array; see [`is strictly`](is-strictly.operator.md) and [`as`](as.operator.md)). Keys ignore case, and `a[1]` is the same element as `a["1"]`. Keys come back in the order they were added (ARR-14). An array used as text is empty. Arrays are copied when put into another variable or passed to a handler. Subscripts apply to variables only.

Read and change a list by position with [`element`](element.chunk.md): `element 2 of tList`, `element -1 of tList`, `put x after element -1 of tList`. A sequence is also called a **list** (`is a list`, `as a list`).

A sequence is stored as a plain list, so `tList[5]` is found straight from its number; a dictionary keeps a hash index, so finding a key takes the same time however big it is.

## Examples

```xtalk
put {"name": "Ada", "langs": ["xTalk", "Rust"]} into u
put u["langs"][2]
put "x" into u["new"]["deep"]
put u["NEW"]["deep"]
```

```output
Rust
x
```

## Related

[`keys`](keys.function.md), [`split`](split.command.md), [`is an array`](is-an-array.operator.md)
