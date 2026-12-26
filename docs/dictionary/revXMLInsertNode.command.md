---
name: revXMLInsertNode
type: command
layer: standard library
status: built
synonyms:
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLInsertNode

Puts a new node beside a node.

## Syntax

```syntax
revXMLInsertNode <tree>, <node>, <name>, <text> [, {"before" | "after"}]
```

## Description

After it, or `before` it. `the result` is the new node's path.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
revXMLInsertNode tTree, "/list/i[1]", "j", "New"
put revXMLChildNames(tTree, "/list", comma, "", false)
```

```output
i,j,i
```

## Related

[`revXMLAddNode`](revXMLAddNode.command.md)
