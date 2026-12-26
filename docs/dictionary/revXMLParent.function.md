---
name: revXMLParent
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLParent

The path of the node a node is in.

## Syntax

```syntax
revXMLParent(<tree>, <node>)
```

## Description

`/` for the root, as in OpenXTalk.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLParent(tTree, "/list/i[2]")
```

```output
/list
```

## Related

[`revXMLFirstChild`](revXMLFirstChild.function.md)
