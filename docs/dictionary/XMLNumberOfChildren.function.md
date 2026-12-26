---
name: XMLNumberOfChildren
type: function
layer: standard library
status: built
synonyms: revXMLNumberOfChildren
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLNumberOfChildren

How many nodes are in a node.

## Syntax

```syntax
XMLNumberOfChildren(<tree>, <node>, <name>, <depth>)
```

## Description

`name` counts only those with that name; empty counts all. A `depth` of 0 counts the nodes directly in it, 1 those in them too, and -1 all.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLNumberOfChildren(tTree, "/list", "i", 0)
```

```output
2
```

## Related

[`XMLChildNames`](XMLChildNames.function.md)
