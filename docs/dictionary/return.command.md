---
name: return
type: command
layer: core syntax
status: built
synonyms:
rules: HND-18
compat: HyperCard, LiveCode
platforms: all
---

# return

Ends a handler; in a function, gives its value; in a command handler, sets `the result`.

## Syntax

```syntax
return [<value>] [for error | for value]
```

`return x for error` (HND-18, as OpenXTalk's dictionary has it) puts x in `the result`: a function gives empty, and a command leaves `it` empty in the handler that called it. `return x for value` empties `the result`: a function gives x, and a command puts x into the caller's `it`. So a caller checks `the result` is empty to know it worked.

```xtalk
function half pNumber
  if pNumber is not a number then return "not a number" for error
  return pNumber / 2 for value
end half
put half(8) & "|" & the result
put "[" & half("x") & "]|" & the result
```

```output
4|
[]|not a number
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
