---
name: xtEditScript
type: command
layer: standard library
category: ide
status: built
synonyms: xtEditSelectedScript, xtMakeScriptEditor, xtLineNumber, xtEditorKeep, xtEditorShow, xtEditorLabel, xtEditorPick, xtEditorApply, xtApplyScript, xtEditorChanged, xtEditorClose, xtEditorMayClose, xtArrangeScripts, xtEditor, xtEditorAdd, xtEditorLayout, xtEditorMove, xtEditorOf, xtEditors, xtFreeEditor, xtGoToHandler, xtHandlerList, xtListHandlers, xtMarkHandler, xtPickEditorView, xtScriptWindows, xtScriptLineNumbers, xtSyncLineNumbers, xtGoToNumberedLine, xtToggleBreak, xtShiftBreaks
rules: IDE-6, IDE-10, IDE-11, IDE-25, DBG-17
compat:
platforms: all
---

# xtEditScript

Opens a script in the Script Editor: what `edit the script of` calls, and Tools > Script Editor.

## Syntax

```syntax
xtEditScript <object reference>
xtEditSelectedScript
```

## Description

The Script Editor is one window with a tab for each open script. A script that is already open has its tab shown. `xtEditSelectedScript`, from the Tools menu, opens the script of the selected object, or of the card when nothing is selected.

**Apply** (`xtEditorApply`) compiles the script and puts it on its object. If it has an error, the error shows at the bottom, its line is selected, and the object keeps its old script. **Close Tab** (`xtEditorClose`) and the window's close box (`xtEditorMayClose`) ask first when changes weren't applied. The other handlers are the editor's own parts.

Beside the script is a list of its handlers: click one to go to it. The one the caret is in is chosen, and the list changes as you type. Left of the script are its line numbers, which scroll with it; click a number to select that line (IDE-25). In the column before them, a click adds or removes a [breakpoint](breakpoint.command.md), and an arrow shows where a script is paused. The **View** menu hides the list or the line numbers, and can give each script a window of its own instead of a tab; switching keeps what you typed. It also has the [color sets](xtUseScriptColors.command.md).

## Examples

```xtalk
create button "Go"
xtEditScript the long id of button "Go"
put "on mouseUp" & return & "put (1" & return & "end mouseUp" into field "Script" of stack "Script Editor"
xtEditorApply
put field "Status" of stack "Script Editor"
```

```output
The script has an error (script line 2): Expected a closing parenthesis here
```

## Related

[`edit script`](edit-script.command.md), [`scriptTextFont`](scriptTextFont.property.md)
