---
name: revXMLAttribute
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLAttribute

The value of one of a node's attributes.

## Syntax

```syntax
revXMLAttribute(<tree>, <node>, <attribute>)
```

## Description

An attribute the node doesn't have gives `xmlerr, can't find attribute`. Upper and lower case count in its name.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLAttribute(tTree, "/list/i[2]", "k")
```

```output
b
```

## Related

[`revXMLAttributes`](revXMLAttributes.function.md), [`revXMLSetAttribute`](revXMLSetAttribute.command.md)
