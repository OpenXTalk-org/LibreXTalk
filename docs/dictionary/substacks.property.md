---
name: substacks
type: property
layer: object model
status: built
synonyms:
rules: SUB-1
compat: LiveCode
platforms: all
---

# substacks

The short names of a stack's substacks, one a line, in the order they were made or loaded; empty for a stack with none. Read-only: make a substack by setting its [`mainStack`](mainStack.property.md). Applies to: stacks.

Stacks imported from OpenXTalk and LiveCode keep their substacks.

## Syntax

```syntax
the substacks of <stack>
```

## Examples

```xtalk
set the name of this stack to "Main"
create stack "Tools"
set the mainStack of stack "Tools" to "Main"
put the substacks of stack "Main"
```

```output
Tools
```

## Related

[`mainStack`](mainStack.property.md)
