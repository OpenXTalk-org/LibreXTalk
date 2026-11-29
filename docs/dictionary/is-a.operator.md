---
name: is a
type: operator
layer: core syntax, engine
status: built
synonyms: is an, is not a, is not an
rules: TYP-1
compat: LiveCode
platforms: all
---

# is a

Checks what kind of value something is: a number, integer, point, rect, boolean, color, or date.

## Syntax

```syntax
<value> is [not] a | an number | integer | point | rect | rectangle | boolean | color | date
```

## Description

A number is any text that reads as one; empty is not. An integer is a number with no fraction (`3.0` is one). A point is two integers and a rect four, separated by commas. A boolean is `true` or `false`, ignoring case. A color is any form the color properties accept. A date is any date or time `convert` can read. `is an array` checks for arrays. `is a` binds like `is`, so `&&` and `&` need parentheses around a check. A word after `is a` that is not a type is an ordinary comparison with a variable named `a`.

## Examples

```xtalk
put 3.0 is an integer
put "10,20" is a point
put "navy" is a color
put "x" is not a number
put (12 is a number) && ("yes" is a boolean)
```

```output
true
true
true
true
true false
```

## Related

[`is an array`](is-an-array.operator.md), [`=`](equals.operator.md)
