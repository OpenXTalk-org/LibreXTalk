---
name: revXMLMatchingNode
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLMatchingNode

The path of the first node in a node whose attribute has a value.

## Syntax

```syntax
revXMLMatchingNode(<tree>, <node>, <name>, <attribute>, <value>, <depth> [, <caseSensitive>])
```

## Description

`name` looks only at nodes with that name; empty looks at all. Empty if none matches. A `depth` of 0 looks at the nodes directly in it, 1 at those in them too, and -1 at all. Case counts in the value only when `caseSensitive` is true.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLMatchingNode(tTree, "/", "i", "k", "B", -1)
```

```output
/list/i[2]
```

## Related

[`revXMLAttributeValues`](revXMLAttributeValues.function.md)
