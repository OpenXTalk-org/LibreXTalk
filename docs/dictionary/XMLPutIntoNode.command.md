---
name: XMLPutIntoNode
type: command
layer: standard library
status: built
synonyms: revXMLPutIntoNode
rules: XML-7
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLPutIntoNode

Sets the text in a node.

## Syntax

```syntax
XMLPutIntoNode <tree>, <node>, <text> [, <textOnly>]
```

## Description

The nodes in it go too, unless `textOnly` is true. Text outside ASCII can be given as it is, or as UTF-8 data.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
XMLPutIntoNode tTree, "/list/i[2]", "2 < 3"
put XMLText(tTree, "/list/i[2]")
```

```output
<i k="b">2 &lt; 3</i>
```

## Related

[`XMLNodeContents`](XMLNodeContents.function.md)
