---
name: XMLNodeContents
type: function
layer: standard library
status: built
synonyms: revXMLNodeContents
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLNodeContents

The text in a node.

## Syntax

```syntax
XMLNodeContents(<tree>, <node>)
```

## Description

The first piece of text directly in it: not the text of the nodes inside it, nor text after them. A path that ends in a number alone names one piece of text: `/list/[2]` is the second.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLNodeContents(tTree, "/list/i[2]")
```

```output
Two
```

## Related

[`XMLPutIntoNode`](XMLPutIntoNode.command.md), [`XMLChildContents`](XMLChildContents.function.md)
