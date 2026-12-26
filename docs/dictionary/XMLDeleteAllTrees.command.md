---
name: XMLDeleteAllTrees
type: command
layer: standard library
status: built
synonyms: revXMLDeleteAllTrees
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLDeleteAllTrees

Takes every tree out of memory.

## Syntax

```syntax
XMLDeleteAllTrees
```

## Description

Every stack's trees, not only those the script made: use `XMLDeleteTree` with your own numbers, unless nothing else can be using them.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLDeleteAllTrees
put XMLTrees() is empty
```

```output
true
```

## Related

[`XMLDeleteTree`](XMLDeleteTree.command.md), [`XMLTrees`](XMLTrees.function.md)
