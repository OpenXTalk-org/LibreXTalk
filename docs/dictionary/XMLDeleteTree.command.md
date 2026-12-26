---
name: XMLDeleteTree
type: command
layer: standard library
status: built
synonyms: revXMLDeleteTree
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLDeleteTree

Takes a tree out of memory.

## Syntax

```syntax
XMLDeleteTree <tree>
```

## Description

Its number isn't used again.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLDeleteTree tTree
put XMLRootNode(tTree)
```

```output
xmlerr, bad document id
```

## Related

[`XMLCreateTree`](XMLCreateTree.function.md), [`XMLDeleteAllTrees`](XMLDeleteAllTrees.command.md)
