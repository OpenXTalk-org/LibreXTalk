---
name: redo
type: command
layer: engine
status: built
synonyms:
rules: EDM-10
compat: 
platforms: all
---

# redo

Makes again the change that `undo` took back.

## Syntax

```syntax
redo
```

## Description

After `undo`, `redo` makes the change again, step by step. A new change made with the pointer tool ends what can be made again. With nothing to make again, it does nothing. The Tools palette's Redo button does it. OpenXTalk reserves the word and doesn't do anything with it.

## Examples

```xtalk
create button "A"
redo
put the number of buttons
```

```output
1
```

## Related

[`undo`](undo.command.md)
