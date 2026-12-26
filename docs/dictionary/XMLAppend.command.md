---
name: XMLAppend
type: command
layer: standard library
status: built
synonyms: revXMLAppend
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLAppend

Adds XML text to the end of a node.

## Syntax

```syntax
XMLAppend <tree>, <parent>, <xmlText>
```

## Description

The text may hold several elements: all are added, as OpenXTalk's Dictionary says (OXT-Beyond adds only the first). `the result` is the first one's path.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLAppend tTree, "/list", "<j>1</j><j>2</j>"
put the result
```

```output
/list/j[1]
```

## Related

[`XMLAddNode`](XMLAddNode.command.md)
