---
name: xtKeepOnScreen
type: command
layer: standard library
category: ide
status: built
synonyms: xtBelowScreenTop, xtScreenArea
rules: WIN-22, MSG-9
compat:
platforms: all
---

# xtKeepOnScreen

Brings one of the IDE's own stacks back below the top of the screen, title bar and all, if its window went above.

## Syntax

```syntax
xtKeepOnScreen <stack name> [, <least height>]
xtBelowScreenTop <stack name>, <rect variable>, <least height>
xtScreenArea()
```

## Description

The stacks that come with the IDE, the Message Box and the Tools palette, keep their title bars below the top of the working screenRect: the part of the screen the system leaves to windows, below a menu bar and above a Dock or taskbar (`the screenRect` where the host doesn't give a working one). There the person can always reach them (WIN-22). When it moves one, the Console gets a warning with the rect before and after. In the IDE any stack opens below that top, with the same warning (WIN-41), and in a standalone its windows open where it puts them; after that, people may put their own stacks' windows anywhere.

`xtKeepOnScreen` moves the named stack's window down if its top went above, keeping its height; given a least height, the window is shorter instead, down to that height, before it moves (the message box, which sits against the bottom of the screen). `xtBelowScreenTop` does the same to a rect in a variable, a rect the stack is about to get, so a window that grows upward stops at the top. `xtScreenArea()` gives the working screenRect, or the screenRect. Where there is no screen, as in `xt`, nothing moves.

The Tools palette calls `xtKeepOnScreen` when it opens and when Tools > Tools Palette is chosen; the message box when it is shown, when a `put` shows it, and when a tab makes it taller.

## Examples

```xtalk
create stack "Palette"
xtKeepOnScreen "Palette"
put the top of stack "Palette" >= 0
```

```output
true
```

## Related

[`showMessageBox`](showMessageBox.message.md), [`screenRect`](screenRect.function.md)
