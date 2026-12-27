---
name: XMLCreateTree
type: function
layer: standard library
status: built
synonyms: revXMLCreateTree
rules: XML-1, XML-2, XML-3, XML-4, XML-6
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLCreateTree

Reads XML text, and gives the number of the tree it made of it.

## Syntax

```syntax
XMLCreateTree(<xmlText>, <strict>, <makeTree>, <sendMessages>)
```

## Description

The other `XML` functions and commands take this number, and a node's path in the tree, such as `/list/i[2]`: names with `/` between, and a number in brackets where several nodes beside each other have the same name (without one, the first). `/` is the root. Names in paths ignore case. `/list/[1]` is the first piece of text in `list`.

When `strict` is true, text that isn't well-formed XML is an error; when it is false, it is read as well as it can be. When `makeTree` is false the text is only checked, and the result is 0. When `sendMessages` is true, the current card is told of each part of the document, in order (XML-10): `XMLStartTree`, `XMLStartNode` with the name and the attributes (`name,value`, one a line), `XMLStartData` with a text, `XMLEndNode` with the name, and `XMLEndTree`. OpenXTalk's names for them, `revXMLStartTree`, `revStartXMLNode`, `revStartXMLData`, `revEndXMLNode`, and `revXMLEndTree`, are sent when nothing handles ours. A document with a mistake sends none.

An error comes back as text that begins with `xmlerr`, from this function and all the others.

Spaces that only lay the document out, between elements with no text beside them, are left out. XML is read as UTF-8, or as its first line or its byte order mark says (UTF-16, ISO-8859-1). Text outside ASCII comes back from the `XML` functions as UTF-8 data, as in OpenXTalk: use `textDecode(it, "UTF-8")`.

A document's own entities work, but one in another file is never read, and a document whose entities stand for more than 10 million characters is refused.

A tree stays in memory until [`XMLDeleteTree`](XMLDeleteTree.command.md).

These are native functions in the standard library, from the `xt-xml` module: a program built without it doesn't have them.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put XMLCreateTree(tText, true, true, false) into tTree
if tTree begins with "xmlerr" then answer tTree
put XMLNodeContents(tTree, "/list/i[2]")
XMLDeleteTree tTree
```

```output
Two
```

## Related

[`XMLCreateTreeFromFile`](XMLCreateTreeFromFile.function.md), [`XMLNodeContents`](XMLNodeContents.function.md), [`XMLText`](XMLText.function.md), [`XMLDeleteTree`](XMLDeleteTree.command.md), [`JSONToArray`](JSONToArray.function.md)
