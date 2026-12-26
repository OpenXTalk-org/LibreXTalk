---
name: XMLAttributeValues
type: function
layer: standard library
status: built
synonyms: revXMLAttributeValues
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLAttributeValues

The values one attribute has in the nodes in a node.

## Syntax

```syntax
XMLAttributeValues(<tree>, <node>, <name>, <attribute>, <delimiter>, <depth>)
```

## Description

`name` looks only at nodes with that name; empty looks at all. A node without the attribute gives an empty value. A `depth` of 0 looks at the nodes directly in it, 1 at those in them too, and -1 at all.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLAttributeValues(tTree, "/list", "i", "k", comma, -1)
```

```output
a,b
```

## Related

[`XMLAttribute`](XMLAttribute.function.md), [`XMLMatchingNode`](XMLMatchingNode.function.md)
