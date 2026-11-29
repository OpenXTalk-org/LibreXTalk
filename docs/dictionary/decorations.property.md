---
name: decorations
type: property
layer: object model
status: built
synonyms:
rules: WIN-7
compat: LiveCode
platforms: all
---

# decorations

What the window frame shows: `default` (by mode), empty for no frame, or a list of title, close, minimize, maximize. Applies to: stacks.

## Syntax

```syntax
the decorations of <object>
set the decorations of <object> to <value>
```

## Examples

```xtalk
set the decorations of this stack to "title,close"
put the decorations of this stack
```

```output
title,close
```
