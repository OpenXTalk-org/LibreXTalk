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

False at first. The pointer tool then uses the stack, as the browse tool does. So do the tools that draw controls and paint. Scripts can still change it. The IDE's own windows, such as the Script Editor, have it true, so they can be used while you edit your stack; set it to false to change one of them by hand.

## Examples

```xtalk
put the cantModify of this stack
```

```output
false
```

## Related

[`cantSelect`](cantSelect.property.md), [`choose`](choose.command.md)
