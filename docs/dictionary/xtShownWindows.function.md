---
name: xtShownWindows
type: function
layer: standard library
category: ide
status: built
synonyms:
rules: WIN-35, WIN-36
compat:
platforms: all
---

# xtShownWindows

The names of the windows a person can see or bring back, front to back, one per line.

## Syntax

```syntax
xtShownWindows()
```

## Description

[`the windows`](mainStacks.function.md) without the hidden stacks; a minimized window is kept. The Windows menu and Gather All Windows work from this list.

## Examples

```xtalk
create stack "Notes"
create stack "Hidden"
hide stack "Hidden"
put xtShownWindows()
```

```output
Notes
Untitled
```

## Related

[`xtWindowMenu`](xtWindowMenu.function.md), [`xtGatherWindows`](xtGatherWindows.command.md)
