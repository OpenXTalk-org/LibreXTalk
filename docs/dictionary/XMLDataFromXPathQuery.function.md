---
name: XMLDataFromXPathQuery
type: function
layer: standard library
status: built
synonyms: revXMLDataFromXPathQuery
rules: XML-8
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLDataFromXPathQuery

The text of the nodes an XPath expression finds in a tree.

## Syntax

```syntax
XMLDataFromXPathQuery(<tree>, <expression> [, <delimiter>])
XMLDataFromXPathQuery(<tree>, <expression>, <textDelimiter>, <nodeDelimiter>)
```

## Description

An element gives all the text in it, and an attribute its value. They come one a line, or with `delimiter` between them. With two delimiters, the first goes between the separate texts in one node, and the second between nodes. See [`XMLEvaluateXPath`](XMLEvaluateXPath.function.md) for the expressions.

## Examples

```xtalk
put replaceText("<shop><book id='a'><price>12</price></book><book id='b'><price>40</price></book></shop>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLDataFromXPathQuery(tTree, "//book/@id", comma)
put XMLDataFromXPathQuery(tTree, "//book[2]/price")
```

```output
a,b
40
```

## Related

[`XMLEvaluateXPath`](XMLEvaluateXPath.function.md), [`XMLNodeContents`](XMLNodeContents.function.md)
