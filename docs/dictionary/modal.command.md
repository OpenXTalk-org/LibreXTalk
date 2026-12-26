---
name: modal
type: command
layer: object model, backend
status: built
synonyms: sheet, drawer
rules: WIN-2, WIN-11, WIN-48
compat: LiveCode
platforms: all
---

# modal

Opens a stack as a window in front of everything; where the host shows windows, the script that opens it waits until it closes.

## Syntax

```syntax
modal stack <stack>
go stack <stack> as modal
sheet <stack> [in <parent stack>]
drawer <stack> [[at] left | right | bottom] [of <parent stack>] [aligned to <edge>]
```

## Description

`the mode of stack` reads it.

`sheet` and `drawer` are OpenXTalk's (WIN-48). On a Mac there, a sheet slides out of its parent's title bar and a drawer out of its side; elsewhere a sheet is a dialog and a drawer a palette. Here they are that on every system: `sheet` is the same as `modal`, and `drawer` the same as [`palette`](palette.command.md), at the stack's own place. The parent stack and the edge are read and not used.

## Examples

```xtalk
create stack "Tool"
modal stack "Tool"
put the mode of stack "Tool"
```

```output
5
```

## Related

[`mode`](mode.property.md), [`go`](go.command.md)
