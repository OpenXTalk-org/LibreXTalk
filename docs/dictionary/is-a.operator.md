---
name: is a
type: operator
layer: core syntax, engine
status: built
synonyms: is an, is not a, is not an
rules: TYP-1, TYP-2, ARR-16, ARR-17, ARR-19
compat: LiveCode
platforms: all
---

# is a

Checks what kind of value something is: a number, integer, point, rect, boolean, color, date, or ASCII string.

## Syntax

```syntax
<value> is [not] a | an number | integer | point | rect | rectangle | boolean | color | date
<value> is [not] an ascii string
<value> is [not] a sequence | list | dictionary | property list | numeric sequence
```

## Description

A number is any text that reads as one; empty is not. Hexadecimal with `0x` counts (`"0x1F"`, `"-0x10"`), and so does an exponent (`"1e3"`), but bare hex digits such as `"3E"` don't: use `baseConvert` for those (VAL-16). An ASCII string has no character above 127 (TYP-2). For arrays (ARR-16): a **sequence** is keyed 1 to N, a **dictionary** has elements, and a **numeric sequence** is keyed by whole numbers with none missing, from any start (0 to N, -3 to 3); an empty array counts only if it was made as one (`[]`, `{}`). `list` is another name for `sequence`, as SenseTalk and xTalk Builder call one (ARR-17), and `property list` (or `propertyList`) another name for `dictionary`, as SenseTalk calls one (ARR-19). These ask about the keys; [`is strictly`](is-strictly.operator.md) also asks how the array was made. An integer is a number with no fraction (`3.0` is one). A point is two integers and a rect four, separated by commas. A boolean is `true` or `false`, ignoring case. A color is any form the color properties accept. A date is any date or time `convert` can read. `is an array` checks for arrays. `is a` binds like `is`, so `&&` and `&` need parentheses around a check. A word after `is a` that is not a type is an ordinary comparison with a variable named `a`.

## Examples

```xtalk
put 3.0 is an integer
put "10,20" is a point
put "navy" is a color
put "x" is not a number
put (12 is a number) && ("yes" is a boolean)
put ("0x1F" is a number) && ("3E" is a number) && ("café" is an ascii string)
```

```output
true
true
true
true
true false
true false false
```

## Related

[`is an array`](is-an-array.operator.md), [`is strictly`](is-strictly.operator.md), [`as`](as.operator.md), [`isNumber`](isNumber.function.md), [`=`](equals.operator.md)
