---
name: revXMLNumberOfChildren
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLNumberOfChildren

How many nodes are in a node.

## Syntax

```syntax
revXMLNumberOfChildren(<tree>, <node>, <name>, <depth>)
```

## Description

`name` counts only those with that name; empty counts all. A `depth` of 0 counts the nodes directly in it, 1 those in them too, and -1 all.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLNumberOfChildren(tTree, "/list", "i", 0)
```

```output
2
```

## Related

[`revXMLChildNames`](revXMLChildNames.function.md)
