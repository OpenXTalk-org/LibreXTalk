---
name: revXMLDeleteNode
type: command
layer: standard library
status: built
synonyms:
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLDeleteNode

Deletes a node, with everything in it.

## Syntax

```syntax
revXMLDeleteNode <tree>, <node>
```

## Description

The nodes after it with the same name get new numbers.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
revXMLDeleteNode tTree, "/list/i[1]"
put revXMLNodeContents(tTree, "/list/i[1]")
```

```output
Two
```

## Related

[`revXMLAddNode`](revXMLAddNode.command.md), [`revXMLDeleteTree`](revXMLDeleteTree.command.md)
