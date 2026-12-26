---
name: lockMoves
type: property
layer: engine
status: built
synonyms:
rules: LCK-4, LCK-5
compat: LiveCode
platforms: all
---

# lockMoves

Whether objects wait to move, so that several can start together. The same as `lock moves` and `unlock moves`.

## Syntax

```syntax
the lockMoves
set the lockMoves to true | false
```

## Description

While it is true, [`move`](move.command.md) commands are kept: the objects stay where they are, and the script goes on at once, with or without `without waiting`. When it is false again, all of them start at the same time, and each gets [`moveStopped`](moveStopped.message.md) when it arrives (LCK-5).

Of two moves kept for one object, only the last is made. `stop moving` drops one that is kept. When the last handler ends, moves unlock by themselves (LCK-4), and the ones kept start then.

## Examples

```xtalk
create button "X"
create button "Y"
set the loc of button "X" to 50,50
set the loc of button "Y" to 50,100
lock moves
move button "X" to 200,50 in 10 ticks
move button "Y" to 200,100 in 10 ticks
put the loc of button "X"
unlock moves
put the number of lines of the movingControls
wait 20 ticks with messages
put the loc of button "X" && the loc of button "Y"
```

```output
50,50
2
200,50 200,100
```

## Related

[`move`](move.command.md), [`movingControls`](movingControls.function.md), [`lock messages`](lock-messages.command.md)
