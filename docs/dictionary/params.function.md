---
name: params
type: function
layer: engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# params

The current handler's name and arguments as one text.

## Syntax

```syntax
params()
the params
```

## Examples

```xtalk
on demo
  put the params
end demo
demo 1, 2
```

## Related

[`param`](param.function.md)
