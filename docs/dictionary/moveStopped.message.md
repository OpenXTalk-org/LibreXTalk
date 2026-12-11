---
name: moveStopped
type: message
layer: standard library
status: built
synonyms:
rules: MOV-2
compat: LiveCode
platforms: all
---

# moveStopped

Sent to an object when a `move ... without waiting` brings it to the end of its path.

## Syntax

```syntax
on moveStopped
```

## Description

It is the move's callback: the script that started the move went on at once, and this tells the object it has arrived. It isn't sent after a move that waited, or after `stop moving`, as in OpenXTalk (checked in OpenXTalk 9.7.1, 2026-12-11). It is sent with `dispatch`, so nothing happens if no handler hears it.

## Examples

```xtalk
create button "Ball"
set the rect of button "Ball" to "0,0,20,20"
set the script of button "Ball" to "on moveStopped; put the loc of me; end moveStopped"
move button "Ball" to 50,10 in 5 ticks without waiting
wait 10 ticks with messages
```

```output
50,10
```

## Related

[`move`](move.command.md), [`stop moving`](stop-moving.command.md), [`movingControls`](movingControls.function.md)
