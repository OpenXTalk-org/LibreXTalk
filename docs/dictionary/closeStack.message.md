---
name: closeStack
type: message
layer: object model
status: built
synonyms:
rules: WIN-3
compat: LiveCode
platforms: all
---

# closeStack

Sent to a stack when its window closes.

## Syntax

```syntax
on closeStack
  <statements>
end closeStack
```

## Examples

```xtalk
create stack "Other"
set the script of stack "Other" to "on closeStack; put closed; end closeStack"
close stack "Other"
```

```output
closed
```

## Related

[`close`](close.command.md)
