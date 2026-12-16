---
name: undo
type: command
layer: engine
status: built
synonyms:
rules: EDM-10
compat: LiveCode
platforms: all
helpers: xtDeleteSelected, xtSetAside
---

# undo

Takes back the last change the person made with the pointer tool.

## Syntax

```syntax
undo
```

## Description

Moving, resizing, the arrow keys, and deleting can be taken back, up to 100 steps, one at a time. A deleted control comes back with its id, its layer, and its text on each card. Changes made by scripts aren't taken back. With nothing to take back, it does nothing. The Edit menu's Undo does it too. In edit mode, Command-Z (Control-Z on Windows and Linux) does it, through `undoKey`.

Typing is taken back separately: in a text field, Command-Z takes back a word at a time, and Shift-Command-Z makes it again, until a script changes the text (KEY-12). With the Script Editor in front, the Edit menu's Undo and Redo do the same for the script.

In OpenXTalk there is one step, and a second `undo` undoes the first.

## Examples

```xtalk
create button "A"
undo
put the number of buttons
```

```output
1
```

## Related

[`redo`](redo.command.md), [`choose`](choose.command.md)
