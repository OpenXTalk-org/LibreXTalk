---
name: <=
type: operator
layer: core syntax, engine
status: built
synonyms: is not greater than, is not more than, is not bigger than, is not after
rules: OPR-7
compat: HyperCard, LiveCode
platforms: all
---

# <=

True if the first value is less or equal.

## Syntax

```syntax
<value> <= <value>
<value> is not greater than <value>
<value> is not more than <value>
<value> is not bigger than <value>
<value> is not after <value>
```

## Description

`is not greater than`, `is not more than`, `is not bigger than`, and `is not after` mean the same (OPR-7).

## Examples

```xtalk
put 2 <= 2
put 10 is not more than 10
```

```output
true
true
```
