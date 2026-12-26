---
name: XMLMatchingNode
type: function
layer: standard library
status: built
synonyms: revXMLMatchingNode
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLMatchingNode

The path of the first node in a node whose attribute has a value.

## Syntax

```syntax
XMLMatchingNode(<tree>, <node>, <name>, <attribute>, <value>, <depth> [, <caseSensitive>])
```

## Description

`name` looks only at nodes with that name; empty looks at all. Empty if none matches. A `depth` of 0 looks at the nodes directly in it, 1 at those in them too, and -1 at all. Case counts in the value only when `caseSensitive` is true.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLMatchingNode(tTree, "/", "i", "k", "B", -1)
```

```output
/list/i[2]
```

## Related

[`XMLAttributeValues`](XMLAttributeValues.function.md)
