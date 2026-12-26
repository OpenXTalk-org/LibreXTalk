---
name: revXMLDeleteTree
type: command
layer: standard library
status: built
synonyms:
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLDeleteTree

Takes a tree out of memory.

## Syntax

```syntax
revXMLDeleteTree <tree>
```

## Description

Its number isn't used again.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
revXMLDeleteTree tTree
put revXMLRootNode(tTree)
```

```output
xmlerr, bad document id
```

## Related

[`revXMLCreateTree`](revXMLCreateTree.function.md), [`revXMLDeleteAllTrees`](revXMLDeleteAllTrees.command.md)
