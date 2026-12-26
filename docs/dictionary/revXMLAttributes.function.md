---
name: revXMLAttributes
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLAttributes

All of a node's attributes, with their values.

## Syntax

```syntax
revXMLAttributes(<tree>, <node>, <afterName>, <afterValue>)
```

## Description

`afterName` goes between a name and its value, and `afterValue` between attributes.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLAttributes(tTree, "/list/i[2]", "=", return)
```

```output
k=b
```

## Related

[`revXMLAttribute`](revXMLAttribute.function.md), [`revXMLAttributeValues`](revXMLAttributeValues.function.md)
