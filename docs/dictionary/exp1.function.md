---
name: exp1
type: function
layer: engine
status: built
synonyms: 
rules: NUM-12
compat: HyperCard, LiveCode
platforms: all
---

# exp1

e raised to a number, minus 1; exact even for numbers very close to 0, where `exp(x) - 1` loses digits.

## Syntax

```syntax
exp1(<number>)
```

## Examples

```xtalk
put exp1(0.001)
```

```output
0.0010005002
```

## Related

[`exp`](exp.function.md), [`ln1`](ln1.function.md)
