---
name: paramCount
type: function
layer: engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# paramCount

How many arguments the current handler was given.

## Syntax

```syntax
paramCount()
the paramCount
```

## Examples

```xtalk
on demo
  put the paramCount
end demo
demo 1, 2, 3
```

```output
3
```

## Related

[`param`](param.function.md)
