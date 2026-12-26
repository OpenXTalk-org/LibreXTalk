---
name: XMLFirstChild
type: function
layer: standard library
status: built
synonyms: revXMLFirstChild
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLFirstChild

The path of the first node in a node.

## Syntax

```syntax
XMLFirstChild(<tree>, <node> [, <texts>])
```

## Description

Empty if there is none. When `texts` is true, a piece of text counts too.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLFirstChild(tTree, "/list")
```

```output
/list/i[1]
```

## Related

[`XMLNextSibling`](XMLNextSibling.function.md), [`XMLParent`](XMLParent.function.md)
