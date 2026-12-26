---
name: XMLInsertNode
type: command
layer: standard library
status: built
synonyms: revXMLInsertNode
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLInsertNode

Puts a new node beside a node.

## Syntax

```syntax
XMLInsertNode <tree>, <node>, <name>, <text> [, {"before" | "after"}]
```

## Description

After it, or `before` it. `the result` is the new node's path.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLInsertNode tTree, "/list/i[1]", "j", "New"
put XMLChildNames(tTree, "/list", comma, "", false)
```

```output
i,j,i
```

## Related

[`XMLAddNode`](XMLAddNode.command.md)
