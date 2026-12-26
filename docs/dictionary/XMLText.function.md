---
name: XMLText
type: function
layer: standard library
status: built
synonyms: revXMLText
rules: XML-5, XML-6
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLText

A tree, or one node of it, as XML text.

## Syntax

```syntax
XMLText(<tree> [, <node> [, <formatted>]])
```

## Description

With no node, or an empty one, the whole document. When `formatted` is true each element goes on a line of its own, set in by its depth, except beside text. Letters outside ASCII are written as numbers (`&#xE9;`) unless the document's first line names an encoding; then the text is UTF-8 data.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLText(tTree, "/list", true)
```

```output
<list>
  <i k="a">One</i>
  <i k="b">Two</i>
</list>
```

## Related

[`XMLCreateTree`](XMLCreateTree.function.md), [`XMLTree`](XMLTree.function.md)
