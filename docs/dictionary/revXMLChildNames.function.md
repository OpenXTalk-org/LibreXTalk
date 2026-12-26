---
name: revXMLChildNames
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLChildNames

The names of the nodes directly in a node.

## Syntax

```syntax
revXMLChildNames(<tree>, <node>, <delimiter>, <name>, <numbers> [, <texts>])
```

## Description

`name` keeps only those with that name; empty lists all. When `numbers` is true each has its number, as `i[2]`. When `texts` is true the pieces of text are listed too, with no name.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLChildNames(tTree, "/list", comma, "", true)
```

```output
i[1],i[2]
```

## Related

[`revXMLNumberOfChildren`](revXMLNumberOfChildren.function.md), [`revXMLChildContents`](revXMLChildContents.function.md), [`revXMLTree`](revXMLTree.function.md)
