---
name: movingControls
type: function
layer: engine
status: built
synonyms:
rules: MOV-2
compat: LiveCode
platforms: all
---

# movingControls

The objects being moved by `move ... without waiting`, one long id per line.

## Syntax

```syntax
the movingControls
movingControls()
```

## Description

An object is listed from the start of its move until it arrives or `stop moving` stops it. It is read only; `movingControls()` is the same.

## Examples

```xtalk
create button "Ball"
set the rect of button "Ball" to "0,0,20,20"
move button "Ball" to 200,10 in 1 second without waiting
put the movingControls is the long id of button "Ball"
stop moving button "Ball"
put the movingControls is empty
```

```output
true
true
```

## Related

[`move`](move.command.md), [`stop moving`](stop-moving.command.md), [`pendingMessages`](pendingMessages.function.md)
