---
name: xtEditorFindMenu
type: command
layer: standard library
category: ide
status: built
synonyms: xtEditorFindBar, xtEditorFindNext, xtEditorFindPrevious, xtEditorReplace, xtEditorReplaceAll, xtEditorGoToLine, xtEditorChangeText, xtEditorFound, xtEditorLooksFor, xtEditorSelection, xtFindAfter, xtOpenEditor, xtCodedText, xtEditorUndo, xtEditorLookUp, xtWordAt, xtEditorIndent, xtIndentOf, xtIndentScript, xtCodeOf, xtBlocksAfter, xtCloseBlock
rules: IDE-13, IDE-22, IDE-15, IDE-16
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

The menu items are `Find...`, `Find Next`, `Find Previous`, `Go to Line...`, and `Look Up in Dictionary`, in the Script menu of the editor's own window, not the IDE's menu bar (IDE-22); Command-F, Command-G, and Command-L work while the editor is in front. They work on the Script Editor in front, and only beep when none is open.

**Find...** shows a bar above the script, with the selected text in it. Return finds the next match, and goes on from the top after the last one. Escape hides the bar. **Replace** replaces the match and finds the next; **Replace All** replaces every one, and Undo takes that back in one step. Upper and lower case are the same. **Look Up in Dictionary** shows the entries for the word selected, or the one the caret is in.

Tab in the script puts every line's indentation right (`xtEditorIndent`): two spaces for each block a line is in. When words are offered, or a snippet is being filled in, Tab does that instead. The other handlers are the editor's own parts.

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
