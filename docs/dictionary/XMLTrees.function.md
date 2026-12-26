---
name: XMLTrees
type: function
layer: standard library
status: built
synonyms: revXMLTrees
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLTrees

The numbers of all trees in memory, one a line.

## Syntax

```syntax
XMLTrees()
```

## Description

Every stack's trees are in the list.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put tTree is among the lines of XMLTrees()
```

```output
true
```

## Related

[`XMLCreateTree`](XMLCreateTree.function.md), [`XMLDeleteTree`](XMLDeleteTree.command.md)
