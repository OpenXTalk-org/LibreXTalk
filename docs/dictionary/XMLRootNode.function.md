---
name: XMLRootNode
type: function
layer: standard library
status: built
synonyms: revXMLRootNode
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLRootNode

The name of a tree's root node.

## Syntax

```syntax
XMLRootNode(<tree>)
```

## Description

Empty if the root has been deleted.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLRootNode(tTree)
```

```output
list
```

## Related

[`XMLCreateTree`](XMLCreateTree.function.md), [`XMLFirstChild`](XMLFirstChild.function.md)
