---
name: <
type: operator
layer: core syntax, engine
status: built
synonyms: is less than, is fewer than, is smaller than, is before, comes before
rules: OPR-7
compat: HyperCard, LiveCode
platforms: all
---

# <

True if the first value is less: numbers by value, text alphabetically ignoring case.

## Syntax

```syntax
<value> < <value>
<value> is less than <value>
<value> is fewer than <value>
<value> is smaller than <value>
<value> is before <value>
<value> comes before <value>
```

## Description

`is less than`, `is fewer than`, `is smaller than`, `is before`, and `comes before` mean the same (OPR-7). Numbers are compared as numbers and anything else as text; dates are text too, so [`convert`](convert.command.md) them to seconds first.

## Examples

```xtalk
put 2 < 10
put "apple" < "Banana"
put 9 is less than 10
put "apple" comes before "pear"
```

```output
true
true
true
true
```
