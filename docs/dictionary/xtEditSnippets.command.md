---
name: xtEditSnippets
type: command
layer: standard library
category: ide
status: built
synonyms: xtSaveSnippets, xtReadSnippets, xtSnippetsFile, xtListSnippets, xtPickSnippet, xtInsertSnippet
rules: IDE-9
compat:
platforms: all
---

# xtEditSnippets

Opens the window where you write your own snippets for the Script Editor.

## Syntax

```syntax
xtEditSnippets
xtInsertSnippet <name>
```

## Description

The Script Editor's Snippets menu has it as **Edit My Snippets...**. Save uses them at once and keeps them in the file `Snippets.txt` of the IDE's support folder ([`xtFolder`](xtFolder.function.md)); a mistake is shown with its line. [`xtSnippets`](xtSnippets.property.md) says how to write them.

`xtInsertSnippet` puts a snippet where the caret last was in a script, as choosing it from the menu does. The other handlers are parts of these.

## Examples

```xtalk norun
xtEditSnippets
```
