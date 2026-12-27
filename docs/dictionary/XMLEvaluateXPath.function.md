---
name: XMLEvaluateXPath
type: function
layer: standard library
status: built
synonyms: revXMLEvaluateXPath
rules: XML-8
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLEvaluateXPath

The paths of the nodes an XPath expression finds in a tree, or the value it works out.

## Syntax

```syntax
XMLEvaluateXPath(<tree>, <expression> [, <delimiter>])
```

## Description

The expression is XPath 1.0: `/shop/book[price<20]`, `//title`, `//book[@id='a']/price`, `count(//book)`. Its names must match in case, unlike a node's path elsewhere. The paths come one a line, or with `delimiter` between them, in the document's order; the other XML functions take them, except an attribute's, which ends with `/@` and its name. An expression that gives a number, a text, or true or false gives just that.

Empty if nothing is found, and an error beginning with `xmlerr` if the expression can't be read. `id()` and the namespace axis aren't built.

## Examples

```xtalk
put replaceText("<shop><book id='a'><price>12</price></book><book id='b'><price>40</price></book></shop>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLEvaluateXPath(tTree, "//book[price<20]")
put XMLEvaluateXPath(tTree, "sum(//price)")
```

```output
/shop/book[1]
52
```

## Related

[`XMLDataFromXPathQuery`](XMLDataFromXPathQuery.function.md), [`XMLMatchingNode`](XMLMatchingNode.function.md)
