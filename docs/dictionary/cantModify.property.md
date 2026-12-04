---
name: cantModify
type: property
layer: object model
status: built
synonyms:
rules: EDM-2
compat: LiveCode
platforms: all
---

# cantModify

Whether the person is kept from changing a stack with the mouse.

## Syntax

```syntax
set the cantModify of <stack> to <true or false>
```

## Description

False at first. The pointer tool then uses the stack, as the browse tool does. Scripts can still change it.

## Examples

```xtalk
put the cantModify of this stack
```

```output
false
```

## Related

[`cantSelect`](cantSelect.property.md), [`choose`](choose.command.md)
