---
name: move
type: command
layer: core syntax, standard library
status: built
synonyms:
helpers: xtMove, xtMoveTo, xtMovePathLength, xtMoveDistance, xtMovePointAt
rules: MOV-1
compat: LiveCode
platforms: all
---

# move

Moves an object to a point, or along a path of points, over a time.

## Syntax

```syntax
move <object> [from <point>] to <point or points> [in <time>] [without waiting]
move <object> [from <point>] relative <dx,dy> [in <time>] [without waiting]
```

## Description

The object's `loc` goes from where it is (or from the `from` point) to the point given, or along several points, one per line, as `the points of graphic "path"` gives them. `relative` moves it by an amount instead. The time is in ticks unless `seconds` or `milliseconds` follows. With no time, it moves at 200 pixels a second (Provisional; LiveCode has `the moveSpeed`).

The loc is set about thirty times a second, so the screen shows the object moving. The script waits until the move is done, unless `without waiting` is given: then each step is a message sent later, and the script goes on at once.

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

## Related

[`send`](send.command.md)
