---
name: XMLMoveNode
type: command
layer: standard library
status: built
synonyms: revXMLMoveNode
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLMoveNode

Moves a node, with everything in it, to another place in its tree.

## Syntax

```syntax
XMLMoveNode <tree>, <node>, <toNode> [, {"before" | "after"} [, {"child" | "sibling"}]]
```

## Description

It goes in `toNode`, as its last node or with `before` its first; or beside it, with `sibling`. `the result` is the path of its new place.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLMoveNode tTree, "/list/i[1]", "/list/i[2]", "after", "sibling"
put XMLChildContents(tTree, "/list", ":", comma, false, 0)
```

```output
i:Two,i:One
```

## Related

[`XMLCopyNode`](XMLCopyNode.command.md)
