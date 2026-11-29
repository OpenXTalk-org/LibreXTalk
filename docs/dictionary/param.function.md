---
name: param
type: function
layer: engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# param

The value of a handler's parameter by number.

## Syntax

```syntax
param(<n>)
```

## Description

`param(0)` is the handler's name.

## Examples

```xtalk
on demo
  put param(2)
end demo
demo "a", "b"
```

```output
b
```

## Related

[`paramCount`](paramCount.function.md), [`params`](params.function.md)
