---
name: revXMLAttributeValues
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLAttributeValues

The values one attribute has in the nodes in a node.

## Syntax

```syntax
revXMLAttributeValues(<tree>, <node>, <name>, <attribute>, <delimiter>, <depth>)
```

## Description

`name` looks only at nodes with that name; empty looks at all. A node without the attribute gives an empty value. A `depth` of 0 looks at the nodes directly in it, 1 at those in them too, and -1 at all.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLAttributeValues(tTree, "/list", "i", "k", comma, -1)
```

```output
a,b
```

## Related

[`revXMLAttribute`](revXMLAttribute.function.md), [`revXMLMatchingNode`](revXMLMatchingNode.function.md)
