---
name: unIconifyStack
type: message
layer: object model, backend
status: built
synonyms:
rules: WIN-8
compat: LiveCode
platforms: all
---

# unIconifyStack

Sent when a minimized stack's window is restored.

## Syntax

```syntax
on unIconifyStack
  <statements>
end unIconifyStack
```

## Examples

```xtalk
set the script of this stack to "on unIconifyStack; put restored; end unIconifyStack"
```

```output

```

## Related

[`iconifyStack`](iconifyStack.message.md)
