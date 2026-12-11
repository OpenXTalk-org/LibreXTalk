---
name: isNumber
type: function
layer: engine
status: built
synonyms:
rules: TYP-5
compat: LiveCode
platforms: all
---

# isNumber

Whether a value reads as a number: `true` or `false`.

## Syntax

```syntax
isNumber(<value>)
```

## Description

The same as `<value> is a number`, as a function: hexadecimal (`0x1F`) and exponents (`1e3`) count, and empty doesn't. The answer is strictly a boolean.

## Examples

```xtalk
put isNumber(5) && isNumber("x") && isNumber(" 0x1F ")
```

```output
true false true
```

## Related

[`is a`](is-a.operator.md), [`is strictly`](is-strictly.operator.md)
