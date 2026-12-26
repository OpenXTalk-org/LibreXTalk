---
name: XMLCopyNode
type: command
layer: standard library
status: built
synonyms: revXMLCopyNode
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLCopyNode

Copies a node, with everything in it, to another place in its tree.

## Syntax

```syntax
XMLCopyNode <tree>, <node>, <toNode> [, {"before" | "after"} [, {"child" | "sibling"}]]
```

## Description

It goes in `toNode`, as its last node or with `before` its first; or beside it, with `sibling`. `the result` is the path of its new place.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLCopyNode tTree, "/list/i[1]", "/list/i[2]", "after", "sibling"
put XMLChildContents(tTree, "/list", ":", comma, false, 0)
```

```output
i:One,i:Two,i:One
```

## Related

[`XMLMoveNode`](XMLMoveNode.command.md)
