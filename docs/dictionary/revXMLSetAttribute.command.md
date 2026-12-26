---
name: revXMLSetAttribute
type: command
layer: standard library
status: built
synonyms:
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLSetAttribute

Sets one of a node's attributes, or adds it.

## Syntax

```syntax
revXMLSetAttribute <tree>, <node>, <attribute>, <value>
```

## Description

A name XML can't have is an error; OpenXTalk takes it.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
revXMLSetAttribute tTree, "/list/i[2]", "k", "z"
put revXMLAttribute(tTree, "/list/i[2]", "k")
```

```output
z
```

## Related

[`revXMLAttribute`](revXMLAttribute.function.md)
