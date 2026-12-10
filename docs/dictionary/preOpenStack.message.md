---
name: preOpenStack
type: message
layer: object model
status: built
synonyms:
rules: WIN-12
compat: LiveCode
platforms: all
---

# preOpenStack

Sent to the card a stack opens on, before the stack is seen.

## Syntax

```syntax
on preOpenStack
  <statements>
end preOpenStack
```

## Description

Opening a stack sends `preOpenStack`, `preOpenCard`, `openStack`, and `openCard`, in that order. The program's first stack gets [`startup`](startup.message.md) before them. A stack that is open already and only comes to the front gets none of them. Use it to set the stack's size and place.

## Examples

```xtalk
create stack "Other"
close stack "Other"
set the script of stack "Other" to "on preOpenStack; put soon; end preOpenStack"
go stack "Other"
```

```output
soon
```

## Related

[`openStack`](openStack.message.md), [`preOpenCard`](preOpenCard.message.md)
