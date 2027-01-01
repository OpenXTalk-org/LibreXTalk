---
name: >
type: operator
layer: core syntax, engine
status: built
synonyms: is greater than, is more than, is bigger than, is after, comes after
rules: OPR-7
compat: HyperCard, LiveCode
platforms: all
---

# >

True if the first value is greater.

## Syntax

```syntax
<value> > <value>
<value> is greater than <value>
<value> is more than <value>
<value> is bigger than <value>
<value> is after <value>
<value> comes after <value>
```

## Description

`is greater than`, `is more than`, `is bigger than`, `is after`, and `comes after` mean the same (OPR-7). Numbers are compared as numbers and anything else as text; dates are text too, so [`convert`](convert.command.md) them to seconds first.

## Examples

```xtalk
put 10 > 2
put 10 is more than 9
put "pear" comes after "apple"
```

```output
true
true
true
```
