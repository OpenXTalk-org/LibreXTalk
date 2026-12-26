---
name: move
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtMove, xtMoveStep, xtStartMoves, xtStopMoving, xtMovePacked, xtMoveUnpacked, xtMovePathLength, xtMoveDistance, xtMovePointAt
rules: MOV-1, MOV-2, LCK-5
compat: LiveCode
platforms: all
---

# move

Moves an object to a point, or along a path of points, over a time.

## Syntax

```syntax
move <object> [from <point>] to <point or points> [in <time>] [without waiting] [without messages]
move <object> [from <point>] relative <dx,dy> [in <time>] [without waiting] [without messages]
```

## Description

The object's `loc` goes from where it is (or from the `from` point) to the point given, or along several points, one per line, as `the points of graphic "path"` gives them. `relative` moves it by an amount instead. The time is in ticks unless `seconds` or `milliseconds` follows. With no time, it moves at [`the moveSpeed`](moveSpeed.property.md), 200 pixels a second unless set; at 0 it is there at once (MOV-3).

The loc is set about thirty times a second, so the screen shows the object moving. The script waits until the move is done; meanwhile clicks, keys, and messages sent `in` some time are handled, unless `without messages` is given (MOV-2).

With `without waiting`, the script goes on at once and the object moves by itself (MOV-2): each step is a message that sends the next, and each step's place comes from the clock, so the move takes its time even on a busy screen. The object is among `the movingControls` until it arrives; then it gets `moveStopped`. `stop moving` stops it where it is, with no `moveStopped`. A new move of an object replaces one it is making. Checked against OpenXTalk 9.7.1, 2026-12-11.

After `lock moves`, objects wait to move until `unlock moves`, which starts them all together (LCK-5): see [`the lockMoves`](lockMoves.property.md).

The parser reads `move`, and the standard library's `xtMove` handler does the moving, in xTalk (MOV-1). A stack can handle `xtMove` itself to move objects its own way. The word is a command only when an object follows, so a handler named `move` still works.

## Examples

```xtalk
create button "Ball"
set the rect of button "Ball" to "0,0,20,20"
move button "Ball" to 110,10 in 10 ticks
put the loc of button "Ball"
move button "Ball" relative 0,50 in 0 ticks
put the loc of button "Ball"
```

```output
110,10
110,60
```

```xtalk
create button "Ball"
set the rect of button "Ball" to "0,0,20,20"
set the script of button "Ball" to "on moveStopped; put the loc of me; end moveStopped"
move button "Ball" to 100,10 in 10 ticks without waiting
put "moving"
wait 20 ticks with messages
```

```output
moving
100,10
```

## Related

[`send`](send.command.md), [`moveStopped`](moveStopped.message.md), [`movingControls`](movingControls.function.md), [`stop moving`](stop-moving.command.md), [`wait`](wait.command.md)
