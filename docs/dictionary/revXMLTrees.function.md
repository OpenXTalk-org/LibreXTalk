---
name: revXMLTrees
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLTrees

The numbers of all trees in memory, one a line.

## Syntax

```syntax
revXMLTrees()
```

## Description

Every stack's trees are in the list.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put tTree is among the lines of revXMLTrees()
```

```output
true
```

## Related

[`revXMLCreateTree`](revXMLCreateTree.function.md), [`revXMLDeleteTree`](revXMLDeleteTree.command.md)
