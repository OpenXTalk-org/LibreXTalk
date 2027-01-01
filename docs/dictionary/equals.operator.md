---
name: =
type: operator
layer: core syntax, engine
status: built
synonyms: is, is equal to
rules: OPR-5, VAL-19, OPR-7
compat: HyperCard, LiveCode
platforms: all
---

# =

True if two values are equal: as numbers if both are numbers, otherwise as text ignoring case.

## Syntax

```syntax
<value> = <value>
<value> is equal to <value>
```

## Description

In an `if` condition, a comma list on either side of `is`, `=`, `<>`, or `is within` is one value, as old scripts write it: `if tColor is 0,0,0 then`, `if x,y is within tRect then` (OPR-5). Inside parentheses and argument lists, commas still separate.

Two arrays are equal when they hold the same keys and values. An array that holds something is not `empty` (VAL-19).

`is equal to` means the same (OPR-7).

## Examples

```xtalk
put 2 = 2.0
put "Abc" is "aBC"
put "0,0,0" into tColor
if tColor is 0,0,0 then put "black"
put 2 is equal to 2.0
```

```output
true
true
black
true
```
