---
name: resumeStack
type: message
layer: object model, backend
status: built
synonyms:
rules: WIN-5
compat: LiveCode
platforms: all
---

# resumeStack

Sent to a stack when its window comes to the front.

## Syntax

```syntax
on resumeStack
  <statements>
end resumeStack
```

## Examples

```xtalk
set the script of this stack to "on resumeStack; put back; end resumeStack"
```

```output

```

## Related

[`suspendStack`](suspendStack.message.md)
