---
name: stack
type: object
layer: object model
status: built
synonyms: stacks, window, wd
rules: OBJ-15, OBJ-16
compat: HyperCard, LiveCode
platforms: all
---

# stack

A stack: a document of cards, backgrounds, and clips, shown as a window.

## Syntax

```syntax
stack <number or name>
stack id <id> [of stack <stack>]
<ordinal> stack
stack <n> of <object>
```

## Description

A new engine starts with one stack named Untitled, holding one background and one card. A stack's id is unique in the engine; the ids of everything in it count from 1 within it.

## Examples

```xtalk
put the short name of this stack
put the number of stacks
```

```output
Untitled
1
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
