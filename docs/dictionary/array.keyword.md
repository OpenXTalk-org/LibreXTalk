---
name: array
type: keyword
layer: core syntax, engine
status: built
synonyms:
rules: VAL-10 to VAL-14, ARR-1 to ARR-9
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

A list literal makes keys 1, 2, 3. Keys ignore case, and `a[1]` is the same element as `a["1"]`. An array used as text is empty. Arrays are copied when put into another variable or passed to a handler. Subscripts apply to variables only.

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
