---
name: lock messages
type: command
layer: engine
status: built
synonyms: unlock messages, lock moves, lock cursor, lock recent, lock menus, lock colorMap, lock clipboard, lock error dialogs
rules: LCK-1, LCK-2, LCK-4
compat: HyperCard, LiveCode
platforms: all
---

# lock messages

Stops the engine sending its own system messages, such as `closeCard` and `openCard` when a script goes to another card, until `unlock messages` or the end of the script.

## Syntax

```syntax
lock messages
unlock messages
lock|unlock moves|cursor|recent|menus|colorMap|clipboard|error dialogs
```

## Description

While messages are locked, a script can move between cards without running their `openCard` and `closeCard` handlers, which makes jobs that visit many cards faster and quieter (LCK-1). Messages a script sends itself with `send` or `dispatch` still arrive. `the lockMessages` tells whether they are locked, and can be set too. It goes back to false when the script ends, as `the lockScreen` does.

The other forms each set a property (LCK-2):

- `lock moves`: `move` commands wait, to start together; see [`lockMoves`](lockMoves.property.md).
- `lock recent`: cards shown aren't added to the cards visited; see [`lockRecent`](lockRecent.property.md).
- `lock menus`: the menu bar stays as it is on the screen; see [`lockMenus`](lockMenus.property.md).
- `lock error dialogs`: an error goes to this object; see [`lockErrorDialogs`](lockErrorDialogs.property.md).
- `lock cursor`: [`the cursor`](cursor.property.md) a script sets stays after its handler ends (CUR-1).
- `lock clipboard`: see [`lock the clipboard`](lock-clipboard.command.md).
- `lock colorMap`: changes nothing on today's screens; see [`lockColorMap`](lockColorMap.property.md).

All but `lock cursor` and `lock colorMap` end by themselves when the last handler ends, even if messages sent `in` some time are still to come (LCK-4).

Each is a command only with one of these words after it, so a handler named `lock` still works.

## Examples

```xtalk
create card "Two"
set the script of this stack to "on openCard" & return & ¬
  "put the short name of this card" & return & "end openCard"
lock messages
go card 1
put the lockMessages
unlock messages
go card "Two"
```

```output
true
Two
```

## Related

[`lockMessages`](lockMessages.property.md), [`lock screen`](lock-screen.command.md), [`send`](send.command.md)
