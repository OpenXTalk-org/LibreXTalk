---
name: XMLTree
type: function
layer: standard library
status: built
synonyms: revXMLTree
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLTree

The names of a node and the nodes in it, as an outline.

## Syntax

```syntax
XMLTree(<tree>, <node>, <delimiter>, <padding>, <numbers>, <depth>)
```

## Description

`padding` goes before each name, once for each step down. When `numbers` is true each has its number, as `i[2]`. A `depth` of 0 shows the node and those directly in it, and -1 all.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLTree(tTree, "/list", return, "- ", true, -1)
```

```output
list[1]
- i[1]
- i[2]
```

## Related

[`XMLChildNames`](XMLChildNames.function.md), [`XMLText`](XMLText.function.md)
