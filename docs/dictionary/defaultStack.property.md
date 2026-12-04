---
name: defaultStack
type: property
layer: object model
status: built
synonyms:
rules: WIN-14
compat: LiveCode
platforms: all
---

# defaultStack

The stack that `this stack`, `this card`, and references without a stack mean.

## Syntax

```syntax
the defaultStack
set the defaultStack to <stack name>
```

## Description

Setting it doesn't open a window or change which one is in front; `go` does both. A handler run by `send` or `dispatch`, or a `setProp` handler, has its object's stack as the default, and the one before comes back when the handler ends, unless it went to a card.

## Examples

```xtalk
create stack "Other"
go stack "Untitled"
set the defaultStack to "Other"
put the short name of this stack
put the topStack
```

```output
Other
stack "Untitled"
```

## Related

[`topStack`](topStack.function.md)
