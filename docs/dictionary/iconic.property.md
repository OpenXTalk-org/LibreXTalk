---
name: iconic
type: property
layer: object model
status: built
synonyms:
rules: WIN-8
compat: LiveCode
platforms: all
---

# iconic

Whether the stack's window is minimized. Applies to: stacks.

## Syntax

```syntax
the iconic of <stack>
set the iconic of <stack> to true | false
```

## Description

Minimizing sends `iconifyStack`; restoring sends `unIconifyStack`.

## Examples

```xtalk
set the iconic of this stack to true
put the iconic of this stack
```

```output
true
```

## Related

[`iconifyStack`](iconifyStack.message.md)
