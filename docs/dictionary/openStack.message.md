---
name: openStack
type: message
layer: object model
status: built
synonyms:
rules: WIN-12
compat: LiveCode
platforms: all
---

# openStack

Sent to the card a stack opens on, when the stack opens.

## Syntax

```syntax
on openStack
  <statements>
end openStack
```

## Description

Opening a stack sends `preOpenStack`, `preOpenCard`, `openStack`, and `openCard`, in that order. A stack that is open already and only comes to the front gets none of them.

## Examples

```xtalk
create stack "Other"
close stack "Other"
set the script of stack "Other" to "on openStack; put welcome; end openStack"
go stack "Other"
```

```output
welcome
```

## Related

[`preOpenStack`](preOpenStack.message.md), [`openCard`](openCard.message.md), [`closeStack`](closeStack.message.md)
