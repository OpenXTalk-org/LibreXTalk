---
name: revXMLFirstChild
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLFirstChild

The path of the first node in a node.

## Syntax

```syntax
revXMLFirstChild(<tree>, <node> [, <texts>])
```

## Description

Empty if there is none. When `texts` is true, a piece of text counts too.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLFirstChild(tTree, "/list")
```

```output
/list/i[1]
```

## Related

[`revXMLNextSibling`](revXMLNextSibling.function.md), [`revXMLParent`](revXMLParent.function.md)
