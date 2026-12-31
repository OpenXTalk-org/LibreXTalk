---
name: mainStack
type: property
layer: object model
status: built
synonyms:
rules: SUB-1, SUB-2
compat: LiveCode
platforms: all
---

# mainStack

The stack a substack belongs to; a mainstack's own name. Setting it to another stack's name makes this stack a substack of that one; setting it to the stack's own name makes it a mainstack again. Applies to: stacks.

A substack is saved in its mainstack's file and loaded with it, but not opened: `go stack` opens it. Messages not handled in a substack go on to its mainstack. Deleting a mainstack deletes its substacks. `stack "Resources" of stack "Main"` is that mainstack's own substack, where others have one of the same name (SUB-4). A substack has no substacks of its own, and a stack with substacks can't become one.

## Syntax

```syntax
the mainStack of <stack>
set the mainStack of <stack> to <stack name>
```

## Examples

```xtalk
set the name of this stack to "Main"
create stack "Tools"
set the mainStack of stack "Tools" to "Main"
put the mainStack of stack "Tools"
```

```output
Main
```

## Related

[`substacks`](substacks.property.md), [`stack`](stack.object.md), [`save`](save.command.md)
