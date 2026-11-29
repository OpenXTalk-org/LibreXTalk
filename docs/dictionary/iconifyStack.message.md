---
name: iconifyStack
type: message
layer: object model, backend
status: built
synonyms:
rules: WIN-8
compat: LiveCode
platforms: all
---

# iconifyStack

Sent when a stack's window is minimized.

## Syntax

```syntax
on iconifyStack
  <statements>
end iconifyStack
```

## Examples

```xtalk
set the script of this stack to "on iconifyStack; put minimized; end iconifyStack"
set the iconic of this stack to true
```

```output

```

## Related

[`unIconifyStack`](unIconifyStack.message.md), [`iconic`](iconic.property.md)
