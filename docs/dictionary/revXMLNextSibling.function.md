---
name: revXMLNextSibling
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLNextSibling

The path of the node after a node, in the same parent.

## Syntax

```syntax
revXMLNextSibling(<tree>, <node> [, <texts>])
```

## Description

Empty after the last one. When `texts` is true, a piece of text counts too.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLNextSibling(tTree, "/list/i[1]")
```

```output
/list/i[2]
```

## Related

[`revXMLPreviousSibling`](revXMLPreviousSibling.function.md), [`revXMLFirstChild`](revXMLFirstChild.function.md)
