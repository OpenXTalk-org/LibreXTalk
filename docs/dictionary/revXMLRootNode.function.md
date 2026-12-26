---
name: revXMLRootNode
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLRootNode

The name of a tree's root node.

## Syntax

```syntax
revXMLRootNode(<tree>)
```

## Description

Empty if the root has been deleted.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLRootNode(tTree)
```

```output
list
```

## Related

[`revXMLCreateTree`](revXMLCreateTree.function.md), [`revXMLFirstChild`](revXMLFirstChild.function.md)
