---
name: return
type: command
layer: core syntax
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# return

Ends a handler; in a function, gives its value; in a command handler, sets `the result`.

## Syntax

```syntax
return [<value>]
```

## Examples

```xtalk
on check
  return "fine"
end check
check
put the result
```

```output
fine
```

## Related

[`function`](function.control.md), [`result`](result.function.md)
