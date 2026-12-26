---
name: XMLSetAttribute
type: command
layer: standard library
status: built
synonyms: revXMLSetAttribute
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLSetAttribute

Sets one of a node's attributes, or adds it.

## Syntax

```syntax
XMLSetAttribute <tree>, <node>, <attribute>, <value>
```

## Description

A name XML can't have is an error; OpenXTalk takes it.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLSetAttribute tTree, "/list/i[2]", "k", "z"
put XMLAttribute(tTree, "/list/i[2]", "k")
```

```output
z
```

## Related

[`XMLAttribute`](XMLAttribute.function.md)
