---
name: suspendStack
type: message
layer: object model, backend
status: built
synonyms:
rules: WIN-5
compat: LiveCode
platforms: all
---

# suspendStack

Sent to the front stack when another window comes in front of it.

## Syntax

```syntax
on suspendStack
  <statements>
end suspendStack
```

## Examples

```xtalk
set the script of this stack to "on suspendStack; put away; end suspendStack"
```

```output

```

## Related

[`resumeStack`](resumeStack.message.md)
