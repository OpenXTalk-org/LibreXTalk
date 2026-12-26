---
name: revXMLChildContents
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLChildContents

The names and texts of the nodes in a node.

## Syntax

```syntax
revXMLChildContents(<tree>, <node>, <afterName>, <afterNode>, <numbers>, <depth>)
```

## Description

`afterName` goes between a name and its text, and `afterNode` between nodes. `numbers` is `false` for names alone, `true` for names with numbers, `full` for whole paths, or `relative` for paths from the node. A `depth` of 0 lists the nodes directly in it, 1 those in them too, and -1 all; the node itself is never listed.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLChildContents(tTree, "/list", "=", return, true, -1)
```

```output
i[1]=One
i[2]=Two
```

## Related

[`revXMLNodeContents`](revXMLNodeContents.function.md), [`revXMLChildNames`](revXMLChildNames.function.md)
