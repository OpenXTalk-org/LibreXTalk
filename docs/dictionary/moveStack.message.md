---
name: moveStack
type: message
layer: object model, backend
status: built
synonyms:
rules: WIN-5
compat: LiveCode
platforms: all
---

# moveStack

Sent after the person moves a stack's window.

## Syntax

```syntax
on moveStack
  <statements>
end moveStack
```

## Examples

```xtalk
set the script of this stack to "on moveStack; put the rect of me; end moveStack"
```

```output

```
