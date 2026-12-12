---
name: showMessageBox
type: message
layer: standard library
category: ide
status: built
synonyms: hideMessageBox, messageBoxShowValue, messageBoxMake, messageBoxTab, messageBoxRun, messageBoxRunScript, messageBoxReopen, messageBoxLayoutScript, messageBoxDivide, messageBoxAboveScreenBottom, messageBoxRemember, messageBoxRecall
rules: MSG-3, MSG-4, MSG-5, MSG-6, MSG-7, MSG-8, MSG-9, MSG-10, MSG-11, WIN-22
compat:
platforms: all
---

# showMessageBox

The standard library's handlers for the message box, a palette stack of its own named "Message Box" (MSG-3).

## Syntax

```syntax
showMessageBox [<location>]
hideMessageBox
messageBoxShowValue
messageBoxMake
messageBoxTab "Message" | "Script"
messageBoxRun <lines>
messageBoxRunScript
```

## Description

`show msg [at <location>]` sends `showMessageBox`, and `hide msg` sends `hideMessageBox`. Where windows are shown (the page, the desktop app), every `put` without a container also sends `messageBoxShowValue`, which puts the value in the stack's Results field, replacing what was there, and shows the stack, as HyperCard's message box did. `messageBoxMake` makes the stack the first time it's needed, without changing the current stack, and with messages locked meanwhile.

The stack has two tabs (MSG-4), which `messageBoxTab` shows. **Message** has a one-line Command field: Return there runs its line. **Script** has a field for several lines, which its Run button runs (`messageBoxRunScript`); the stack grows downward to show it, keeping its top left corner, and moves up only as far as the bottom of the screen makes it (MSG-11). Both run with `messageBoxRun`: `do` in the front stack that isn't a palette, not in the message box. As in HyperCard and LiveCode, the lines can't define handlers; those go in an object's script. Both tabs show the Results field.

The window can be resized, and its fields follow it (MSG-5): [`xtStick`](xtStick.command.md) gives each control the geometry library's settings (`cREVGeometry`), as pieces and distances in pixels from the card's right or bottom edge (`"scaleRight -2,scaleBottom -114"`). In the Message tab, Command is one line with no scrollbars, and Results shows every line of what was put, with a scrollbar. In the Script tab, a bar between Run and Results can be dragged to give the script or its results more room; the Message tab has none, since its window's height gives Results its room. If the window was closed, a `put`, `show message box`, or Tools > Message Box in the page's menus opens it again (`messageBoxReopen`), without changing the current stack. Its title bar always stays below the top of the working screenRect, the part of the screen the system leaves to windows: a tab that makes the window taller makes it shorter instead, or moves it down, and showing it (or a `put`) brings back a window whose top went above ([`xtKeepOnScreen`](xtKeepOnScreen.command.md), WIN-22). Each tab comes back at the height it was last given. The window can't be dragged narrower than 240 pixels; the Message tab is at least 100 high, and the Script tab at least 180 ([`minWidth`](minWidth.property.md), WIN-20). Return in any other field goes on as usual.

The messages go through the current card's message path, so a stack can handle them to change how its message box works. Where no windows are shown, as in `xt`, `put` goes to the terminal and no stack is made unless a script shows it.

In the Command line, Up and Down go through the lines run there (MSG-10): up shows the one before, down the one after, and past the newest, what was being typed. The last 50 are kept while the page is open.

## Examples

```xtalk
show msg at 200,150
put the mode of stack "Message Box"
hide msg
```

```output
palette
```

## Related

[`msg`](msg.keyword.md), [`put`](put.command.md)
