---
name: xtEditMenu
type: command
layer: standard library
category: ide
status: built
synonyms:
rules: MNU-24, MNU-25, MNU-26, MNU-34, CPY-7
compat:
platforms: all
---

# xtEditMenu

Does what the IDE's Edit menu item names, on what is selected: Cut, Copy, Paste, Clear, Duplicate, or Select All.

## Syntax

```syntax
xtEditMenu <item>
```

## Description

In the Mac app the system does Cut, Copy, Paste, Clear, and Select All itself, in whatever has the keyboard focus, with the standard keys, except while objects are edited and no field has the focus (MNU-34). In a web page, and in the IDE built with every stack in one window, the Menubar stack calls `xtEditMenu` with the item's name instead.

With the Pointer tool, Cut, Copy, Paste, and Clear act on the selected objects, and Select All selects the visible controls on the card the topStack shows. Otherwise they act on the selected text; Select All selects all the text of the field with the focus. Duplicate (MNU-25) clones each selected object, with the Pointer tool only; with nothing selected it asks, then clones the topStack's current card, unless the stack's `cantModify` is true (MNU-26). Deselect All is [`select empty`](select.command.md).

In a window that can't be edited, such as the Script Editor, Cut, Copy, and Paste act on the text of the field with the focus (CPY-7).

## Examples

```xtalk
create stack "Sketch"
create button "One"
create button "Two"
go stack "Sketch"
choose pointer tool
xtEditMenu "Select All"
put the number of lines of the selectedObject
choose browse tool
```

```output
2
```

## Related

[`select`](select.command.md), [`cut`](cut.command.md), [`copy`](copy.command.md), [`paste`](paste.command.md)
