---
name: XMLParent
type: function
layer: standard library
status: built
synonyms: revXMLParent
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLParent

The path of the node a node is in.

## Syntax

```syntax
XMLParent(<tree>, <node>)
```

## Description

`/` for the root, as in OpenXTalk.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLParent(tTree, "/list/i[2]")
```

```output
/list
```

## Related

[`XMLFirstChild`](XMLFirstChild.function.md)
