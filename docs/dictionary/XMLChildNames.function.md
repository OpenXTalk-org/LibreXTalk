---
name: XMLChildNames
type: function
layer: standard library
status: built
synonyms: revXMLChildNames
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLChildNames

The names of the nodes directly in a node.

## Syntax

```syntax
XMLChildNames(<tree>, <node>, <delimiter>, <name>, <numbers> [, <texts>])
```

## Description

`name` keeps only those with that name; empty lists all. When `numbers` is true each has its number, as `i[2]`. When `texts` is true the pieces of text are listed too, with no name.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLChildNames(tTree, "/list", comma, "", true)
```

```output
i[1],i[2]
```

## Related

[`XMLNumberOfChildren`](XMLNumberOfChildren.function.md), [`XMLChildContents`](XMLChildContents.function.md), [`XMLTree`](XMLTree.function.md)
