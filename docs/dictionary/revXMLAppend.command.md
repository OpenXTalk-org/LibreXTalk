---
name: revXMLAppend
type: command
layer: standard library
status: built
synonyms:
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLAppend

Adds XML text to the end of a node.

## Syntax

```syntax
revXMLAppend <tree>, <parent>, <xmlText>
```

## Description

The text may hold several elements: all are added, as OpenXTalk's Dictionary says (OXT-Beyond adds only the first). `the result` is the first one's path.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
revXMLAppend tTree, "/list", "<j>1</j><j>2</j>"
put the result
```

```output
/list/j[1]
```

## Related

[`revXMLAddNode`](revXMLAddNode.command.md)
