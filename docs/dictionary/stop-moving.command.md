---
name: stop moving
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtStopMoving
rules: MOV-2
compat: LiveCode
platforms: all
---

# stop moving

Stops an object that `move ... without waiting` is moving, where it is.

## Syntax

```syntax
stop moving <object>
```

## Description

The object stays at the place it had reached and gets no `moveStopped`, as in OpenXTalk (checked in OpenXTalk 9.7.1, 2026-12-11). Stopping an object that isn't moving does nothing. The standard library's `xtStopMoving` cancels the move's next step.

## Examples

```xtalk
create button "Ball"
set the rect of button "Ball" to "0,0,20,20"
move button "Ball" to 300,10 in 2 seconds without waiting
stop moving button "Ball"
put the loc of button "Ball"
```

```output
10,10
```

## Related

[`move`](move.command.md), [`moveStopped`](moveStopped.message.md), [`movingControls`](movingControls.function.md)
