---
name: destroyWindow
type: property
layer: engine
status: partial
synonyms: 
rules: WIN-45
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# destroyWindow

Whether closing a stack frees what its window uses.

## Syntax

```syntax
the destroyWindow of <stack>
set the destroyWindow of <stack> to {true | false}
```

## Description

False for a new stack (WIN-45). Partial: it is kept for stacks from OpenXTalk that set it, but has no effect: a closed window in libreXTalk keeps nothing to free, and externals are loaded another way. To take a stack out of memory, use [`destroyStack`](destroyStack.property.md). From MetaCard.

## Examples

```xtalk
create stack "Scratch"
set the destroyWindow of stack "Scratch" to true
put the destroyWindow of stack "Scratch"
```

```output
true
```
