---
name: throw
type: command
layer: core syntax, engine
status: built
synonyms:
rules:
compat: LiveCode
platforms: all
---

# throw

Raises a runtime error with a message.

## Syntax

```syntax
throw <message>
```

## Examples

```xtalk
try
  throw "bad input"
catch e
  put e
end try
```

```output
bad input
```

## Related

[`try`](try.control.md)
