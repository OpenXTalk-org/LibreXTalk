---
name: revXMLPreviousSibling
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLPreviousSibling

The path of the node before a node, in the same parent.

## Syntax

```syntax
revXMLPreviousSibling(<tree>, <node> [, <texts>])
```

## Description

Empty before the first one. When `texts` is true, a piece of text counts too.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLPreviousSibling(tTree, "/list/i[2]")
```

```output
/list/i[1]
```

## Related

[`revXMLNextSibling`](revXMLNextSibling.function.md)
