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

A stack may be named by the path of its file, as in MetaCard and LiveCode: `the uPrefs of stack "/Users/me/Prefs.rev"` reads the file into memory if no stack came from it yet (without opening a window), and finds the stack that did. `there is a stack "<path>"` is true when that file holds a stack (SFM-9).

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
