---
name: result
type: function
layer: engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# result

The value a command handler returned, or the outcome of the last command that sets it.

## Syntax

```syntax
the result
```

## Description

Dialogs set it to Cancel when cancelled; `send ... in` sets it to the message id; shells set it to the exit status.

## Examples

```xtalk
on check
  return "ok"
end check
check
put the result
```

```output
ok
```

## Related

[`return`](return.command.md)
