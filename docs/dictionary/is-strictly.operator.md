---
name: is strictly
type: operator
layer: engine
status: built
synonyms: is not strictly
rules: TYP-3, ARR-15, ARR-17, ARR-19
compat: LiveCode
platforms: all
---

# is strictly

Whether a value was made as a particular kind: a boolean, integer, real, string, binary string, array, or nothing.

## Syntax

```syntax
<value> is [not] strictly nothing
<value> is [not] strictly a | an boolean | integer | real | string | binary string | array | sequence | list | dictionary | property list
```

## Description

Where [`is a`](is-a.operator.md) asks what a value can be read as, `is strictly` asks how it was made. The kinds follow OpenXTalk's exactly, so scripts written for it check the same way (observed in OpenXTalk 9.7.1, 2026-12-11):

- **nothing:** a variable that was never set, or what a handler gives back with no value to return.
- **boolean:** `true`, `false`, and what comparisons, `not`, `and`, `or`, `is a`, `there is`, `exists` and `isNumber` give. The text `"true"` is a string.
- **integer:** counts and positions: `the length`, `the number of`, the offset functions, `charToNum`, `byteToNum`, `the paramCount`.
- **real:** every arithmetic result and math function, even `2 + 3`, `-5`, `trunc`, `round` and `random`, and `the ticks`, `the seconds` and `the milliseconds`.
- **string:** everything else: text written in a script (even `5`), `&` results, an array's elements, `empty`.
- **binary string:** binary data, such as `numToByte` gives.
- **array:** an array.
- **sequence** (or **list**, ARR-17): an array keyed 1 to N, or an empty one made as a sequence (`[]`, `empty as a sequence`), unless it was made as a dictionary (ARR-15).
- **dictionary** (or **property list**, ARR-19): an array made as a dictionary (`{...}`, `as a dictionary`), or one with elements that isn't a sequence.

A value keeps its kind when it is put into a variable, passed to a handler, or returned. Its kind changes nothing else: `2 + 3` and `"5"` are still equal. To give a value a kind, use [`as`](as.operator.md).

## Examples

```xtalk
put (2 + 3) is strictly a real
put 5 is strictly a string
put (the length of "abc") is strictly an integer
put (1 < 2) is strictly a boolean
put ("5" as an integer) is strictly an integer
```

```output
true
true
true
true
true
```

## Related

[`as`](as.operator.md), [`is a`](is-a.operator.md), [`is an array`](is-an-array.operator.md)
