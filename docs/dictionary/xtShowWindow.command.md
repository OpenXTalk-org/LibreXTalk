---
name: xtShowWindow
type: command
layer: standard library
category: ide
status: built
synonyms:
rules: WIN-35
compat:
platforms: all
---

# xtShowWindow

Brings a stack's window to the front, as choosing it in the web IDE's Windows menu does.

## Syntax

```syntax
xtShowWindow <stackName>
```

## Description

A minimized window is brought back first. A name no stack has does nothing.

## Examples

```xtalk
create stack "Notes"
set the iconic of stack "Notes" to true
go stack "Untitled"
xtShowWindow "Notes"
put the short name of the topStack && the iconic of stack "Notes"
```

```output
Notes false
```

## Related

[`xtWindowMenu`](xtWindowMenu.function.md)
