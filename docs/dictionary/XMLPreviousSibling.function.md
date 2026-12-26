---
name: XMLPreviousSibling
type: function
layer: standard library
status: built
synonyms: revXMLPreviousSibling
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLPreviousSibling

The path of the node before a node, in the same parent.

## Syntax

```syntax
XMLPreviousSibling(<tree>, <node> [, <texts>])
```

## Description

Empty before the first one. When `texts` is true, a piece of text counts too.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLPreviousSibling(tTree, "/list/i[2]")
```

```output
/list/i[1]
```

## Related

[`XMLNextSibling`](XMLNextSibling.function.md)
