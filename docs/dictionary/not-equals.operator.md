---
name: <>
type: operator
layer: core syntax, engine
status: built
synonyms: is not, is not equal to, does not equal
rules: OPR-7
compat: HyperCard, LiveCode
platforms: all
---

# <>

True if two values differ.

## Syntax

```syntax
<value> <> <value>
<value> is not equal to <value>
<value> does not equal <value>
```

## Description

`is not equal to` and `does not equal` mean the same (OPR-7).

## Examples

```xtalk
put 1 <> 2
put "a" is not "A"
put "a" does not equal "b"
```

```output
true
false
true
```
