---
name: revXMLAddNode
type: command
layer: standard library
status: built
synonyms:
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLAddNode

Puts a new node in a node.

## Syntax

```syntax
revXMLAddNode <tree>, <parent>, <name>, <text> [, {"before" | "after"}]
```

## Description

Last, or first with `before`. `the result` is the new node's path. A name XML can't have is an error; OpenXTalk takes it.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
revXMLAddNode tTree, "/list", "j", "Three"
put the result
```

```output
/list/j
```

## Related

[`revXMLInsertNode`](revXMLInsertNode.command.md), [`revXMLAppend`](revXMLAppend.command.md), [`revXMLSetAttribute`](revXMLSetAttribute.command.md)
