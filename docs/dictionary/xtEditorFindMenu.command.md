---
name: xtEditorFindMenu
type: command
layer: standard library
category: ide
status: built
synonyms: xtEditorFindBar, xtEditorFindNext, xtEditorFindPrevious, xtEditorReplace, xtEditorReplaceAll, xtEditorGoToLine, xtEditorChangeText, xtEditorFound, xtEditorLooksFor, xtEditorSelection, xtFindAfter, xtOpenEditor, xtCodedText, xtEditorUndo
rules: IDE-13
compat:
platforms: all
---

# xtEditorFindMenu

Finds and replaces text in the Script Editor, or goes to a line: what the Find items of the Edit menu do.

## Syntax

```syntax
xtEditorFindMenu <menu item>
```

## Description

The menu items are `Find...`, `Find Next`, `Find Previous`, and `Go to Line...`. They work on the Script Editor in front, and only beep when none is open.

**Find...** shows a bar above the script, with the selected text in it. Return finds the next match, and goes on from the top after the last one. Escape hides the bar. **Replace** replaces the match and finds the next; **Replace All** replaces every one, and Undo takes that back in one step. Upper and lower case are the same. The other handlers are the bar's own parts.

## Examples

```xtalk
create button "Go"
set the script of button "Go" to "on mouseUp" & return & "beep" & return & "end mouseUp"
edit the script of button "Go"
put "beep" into field "Find" of stack "Script Editor"
xtEditorFindMenu "Find Next"
put the selectedLine && the selectedText
```

```output
line 2 of field 1 beep
```

## Related

[`xtEditScript`](xtEditScript.command.md), [`find`](find.command.md), [`replace`](replace.command.md)
