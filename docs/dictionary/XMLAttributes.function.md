---
name: XMLAttributes
type: function
layer: standard library
status: built
synonyms: revXMLAttributes
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLAttributes

All of a node's attributes, with their values.

## Syntax

```syntax
XMLAttributes(<tree>, <node>, <afterName>, <afterValue>)
```

## Description

`afterName` goes between a name and its value, and `afterValue` between attributes.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLAttributes(tTree, "/list/i[2]", "=", return)
```

```output
k=b
```

## Related

[`XMLAttribute`](XMLAttribute.function.md), [`XMLAttributeValues`](XMLAttributeValues.function.md)
