---
name: destroyStack
type: property
layer: engine
status: built
synonyms: 
rules: WIN-45, OXT-26
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# destroyStack

Whether closing a stack takes it out of memory, with the other stacks of its stack file.

## Syntax

```syntax
the destroyStack of <stack>
set the destroyStack of <stack> to {true | false}
```

## Description

False for a new stack, so a closed stack stays in memory and opens again as it was. When a stack closes and a stack of its file (its mainstack or a substack) has destroyStack true, the mainstack and its substacks are removed from memory once none of them is open and every running handler has finished (WIN-45). A stack opened again before then stays. The file the stack came from isn't touched: despite its name, this doesn't delete or harm a stack, but changes not yet saved are lost. A file whose stacks are the only ones in memory stays. OpenXTalk's stack files keep it, and libreXTalk reads and saves it there (OXT-26). File > Close and Remove from Memory in the IDE does the same for the front stack's file at once (WIN-46). See also [`destroyWindow`](destroyWindow.property.md) and [`delete`](delete.command.md). From MetaCard.

## Examples

```xtalk
create stack "Scratch"
set the destroyStack of stack "Scratch" to true
put the destroyStack of stack "Scratch"
```

```output
true
```
