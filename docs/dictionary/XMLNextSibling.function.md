---
name: XMLNextSibling
type: function
layer: standard library
status: built
synonyms: revXMLNextSibling
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLNextSibling

The path of the node after a node, in the same parent.

## Syntax

```syntax
XMLNextSibling(<tree>, <node> [, <texts>])
```

## Description

Empty after the last one. When `texts` is true, a piece of text counts too.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLNextSibling(tTree, "/list/i[1]")
```

```output
/list/i[2]
```

## Related

[`XMLPreviousSibling`](XMLPreviousSibling.function.md), [`XMLFirstChild`](XMLFirstChild.function.md)
