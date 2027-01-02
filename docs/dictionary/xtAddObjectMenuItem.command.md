---
name: xtAddObjectMenuItem
type: command
layer: standard library
category: ide
status: built
synonyms: xtRemoveObjectMenuItem, xtObjectMenu, xtObjectMenuItems, xtMenuObjects, xtItemIsFor, xtPickObjectMenu, xtEditRowTemplate, xtRefreshRows, xtEditHotSpot, xtHotSpotPick, xtEditScripts, xtEditCardScript, xtEditStackScript, xtObjectCut, xtObjectCopy, xtObjectPaste, xtObjectDuplicate, xtObjectClear, xtBringToFront, xtSendToBack, xtEditGroup, xtStopEditingGroup, xtEditPoints, xtEditFillGradient, xtEditLineGradient, xtEditNoHandles
rules: IDE-12, EDT-4, GRC-33, DGR-18, CUR-8
compat:
platforms: all
---

# xtAddObjectMenuItem

Adds an item to the menu that a right click on an object opens while editing.

## Syntax

```syntax
xtAddObjectMenuItem <label>, <message>
xtAddObjectMenuItem <label>, <message>, <kinds>
xtRemoveObjectMenuItem <label>
```

## Description

With the Pointer tool, a right click (or Control-click on a Mac) selects the object under the mouse and opens the menu. When several objects are selected and one of them is clicked, the menu is for all of them. On an empty place it is for the card.

When the item is chosen, the message goes to the object whose script added it, with the long ids of the objects, one a line. An item isn't shown once that object is gone. *Kinds* says what must be selected: kinds of objects such as `"button,field"`, `"control"` for any control, or nothing for anything.

An item with the label of one already there takes its place, so a stack can replace or remove the IDE's own items. The label `-` is a line between items. Items last until the IDE is closed, so a stack adds its own as it opens. A stack that handles `xtObjectMenu` itself can show another menu.

The other handlers are the IDE's own items and the menu's parts.

## Examples

```xtalk
create button "Go"
set the script of this card to "on addItem; xtAddObjectMenuItem " & quote & "Make Wide" & quote & ", " & quote & "makeWide" & quote & ", " & quote & "button" & quote & "; end addItem" & return & "on makeWide pObjects; set the width of pObjects to 200; end makeWide"
send "addItem" to this card
select button "Go"
xtObjectMenu
xtPickObjectMenu "Make Wide"
put the width of button "Go"
```

```output
200
```

## Related

[`popup`](popup.command.md), [`xtEditScript`](xtEditScript.command.md), [`selectedObject`](selectedObject.function.md)
