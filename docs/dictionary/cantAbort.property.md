---
name: cantAbort
type: property
layer: object model
status: built
synonyms:
rules: INT-1 to INT-3
compat: LiveCode, OpenXTalk
platforms: all
---

# cantAbort

Whether the person is kept from stopping a stack's handlers with a key. Applies to: stacks.

## Syntax

```syntax
the cantAbort of <stack>
set the cantAbort of <stack> to {true | false}
```

## Description

False for a new stack. While it is true, Command-period (Control-period or Control-Break off a Mac) doesn't stop a script if any handler running is in this stack; it makes [`the interrupt`](interrupt.function.md) true instead. [`allowInterrupts`](allowInterrupts.property.md) does the same for every stack.

## Examples

```xtalk
put the cantAbort of this stack
set the cantAbort of this stack to true
put the cantAbort of this stack
```

```output
false
true
```

## Related

[`allowInterrupts`](allowInterrupts.property.md), [`interrupt`](interrupt.function.md), [`cantModify`](cantModify.property.md)
