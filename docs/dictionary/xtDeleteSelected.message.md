---
name: xtDeleteSelected
type: message
layer: standard library
category: ide
status: built
synonyms:
rules: EDM-10
compat:
platforms: all
---

# xtDeleteSelected

Deletes controls the way the person does with the pointer tool and the Delete key: each gets its message first, and `undo` brings them back.

## Syntax

```syntax
xtDeleteSelected <list>
```

## Description

When the person deletes the selected controls in edit mode, the engine sends `xtDeleteSelected` to the card with a line for each control: its long id, a tab, and the message it gets first (`deleteButton`, `deleteField`, `deleteGraphic`, and so on, as in OpenXTalk). The standard library's handler sends each control its message, then sets the controls aside, so `undo` (or Edit > Undo, or the Tools palette's Undo) brings them back.

An IDE add-on can call it to delete controls with undo, or handle the message in a stack, a front script, or a library to see or change what is deleted; `pass xtDeleteSelected` lets the library delete them. Setting aside is only for the standard library, so a handler that doesn't pass it keeps the controls.

## Examples

```xtalk
create button "A"
set the script of button "A" to "on deleteButton; put the short name of me && " & quote & "goes" & quote & "; end deleteButton"
xtDeleteSelected the long id of button "A" & tab & "deleteButton"
put there is a button "A"
undo
put there is a button "A"
```

```output
A goes
false
true
```

## Related

[`undo`](undo.command.md), [`delete`](delete.command.md)
