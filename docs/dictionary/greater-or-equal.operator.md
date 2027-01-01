---
name: >=
type: operator
layer: core syntax, engine
status: built
synonyms: is not less than, is not fewer than, is not smaller than, is not before
rules: OPR-7
compat: HyperCard, LiveCode
platforms: all
---

# >=

True if the first value is greater or equal.

## Syntax

```syntax
<value> >= <value>
<value> is not less than <value>
<value> is not fewer than <value>
<value> is not smaller than <value>
<value> is not before <value>
```

## Description

`is not less than`, `is not fewer than`, `is not smaller than`, and `is not before` mean the same (OPR-7).

## Examples

```xtalk
put 1 >= 2
put 10 is not less than 10
```

```output
false
true
```
