---
name: revXMLDeleteAllTrees
type: command
layer: standard library
status: built
synonyms:
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLDeleteAllTrees

Takes every tree out of memory.

## Syntax

```syntax
revXMLDeleteAllTrees
```

## Description

Every stack's trees, not only those the script made: use `revXMLDeleteTree` with your own numbers, unless nothing else can be using them.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
revXMLDeleteAllTrees
put revXMLTrees() is empty
```

```output
true
```

## Related

[`revXMLDeleteTree`](revXMLDeleteTree.command.md), [`revXMLTrees`](revXMLTrees.function.md)
