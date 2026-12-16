---
name: compound
type: function
layer: engine
status: built
synonyms: 
rules: NUM-11
compat: HyperCard, LiveCode
platforms: all
---

# compound

What 1 grows to at an interest rate per period over a number of periods: (1 + rate) ^ periods.

## Syntax

```syntax
compound(<rate>, <periods>)
```

## Examples

```xtalk
put compound(0.1, 10)
```

```output
2.5937424601
```

## Related

[`annuity`](annuity.function.md)
