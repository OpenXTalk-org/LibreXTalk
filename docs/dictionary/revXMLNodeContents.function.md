---
name: revXMLNodeContents
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLNodeContents

The text in a node.

## Syntax

```syntax
revXMLNodeContents(<tree>, <node>)
```

## Description

The first piece of text directly in it: not the text of the nodes inside it, nor text after them. A path that ends in a number alone names one piece of text: `/list/[2]` is the second.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
put revXMLNodeContents(tTree, "/list/i[2]")
```

```output
Two
```

## Related

[`revXMLPutIntoNode`](revXMLPutIntoNode.command.md), [`revXMLChildContents`](revXMLChildContents.function.md)
