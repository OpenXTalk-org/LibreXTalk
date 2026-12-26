---
name: XMLDeleteNode
type: command
layer: standard library
status: built
synonyms: revXMLDeleteNode
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLDeleteNode

Deletes a node, with everything in it.

## Syntax

```syntax
XMLDeleteNode <tree>, <node>
```

## Description

The nodes after it with the same name get new numbers.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLDeleteNode tTree, "/list/i[1]"
put XMLNodeContents(tTree, "/list/i[1]")
```

```output
Two
```

## Related

[`XMLAddNode`](XMLAddNode.command.md), [`XMLDeleteTree`](XMLDeleteTree.command.md)
