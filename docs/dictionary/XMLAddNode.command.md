---
name: XMLAddNode
type: command
layer: standard library
status: built
synonyms: revXMLAddNode
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLAddNode

Puts a new node in a node.

## Syntax

```syntax
XMLAddNode <tree>, <parent>, <name>, <text> [, {"before" | "after"}]
```

## Description

Last, or first with `before`. `the result` is the new node's path. A name XML can't have is an error; OpenXTalk takes it.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLAddNode tTree, "/list", "j", "Three"
put the result
```

```output
/list/j
```

## Related

[`XMLInsertNode`](XMLInsertNode.command.md), [`XMLAppend`](XMLAppend.command.md), [`XMLSetAttribute`](XMLSetAttribute.command.md)
