---
name: XMLAttribute
type: function
layer: standard library
status: built
synonyms: revXMLAttribute
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLAttribute

The value of one of a node's attributes.

## Syntax

```syntax
XMLAttribute(<tree>, <node>, <attribute>)
```

## Description

An attribute the node doesn't have gives `xmlerr, can't find attribute`. Upper and lower case count in its name.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLAttribute(tTree, "/list/i[2]", "k")
```

```output
b
```

## Related

[`XMLAttributes`](XMLAttributes.function.md), [`XMLSetAttribute`](XMLSetAttribute.command.md)
