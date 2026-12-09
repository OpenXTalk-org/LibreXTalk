---
name: -
type: operator
layer: core syntax, engine
status: built
synonyms:
rules: OPR-7
compat: HyperCard, LiveCode
platforms: all
---

# -

Subtracts, or with one operand makes it negative.

Empty counts as 0, as in the other arithmetic operators (OPR-7): `put empty - 5` puts -5, and `-empty` is 0.

## Syntax

```syntax
<number> - <number>
-<number>
```

## Examples

```xtalk
put 10 - 4
put -(2 + 3)
```

```output
6
-5
```
