---
name: annuity
type: function
layer: engine
status: built
synonyms: 
rules: NUM-11
compat: HyperCard, LiveCode
platforms: all
---

# annuity

The present value of a payment of 1 made at the end of each of a number of periods, at an interest rate per period: (1 - (1 + rate) ^ -periods) / rate. At a rate of 0 it is the number of periods.

## Syntax

```syntax
annuity(<rate>, <periods>)
```

## Examples

```xtalk
put annuity(0.1, 10)
```

```output
6.1445671057
```

## Related

[`compound`](compound.function.md)
