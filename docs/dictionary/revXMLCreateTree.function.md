---
name: revXMLCreateTree
type: function
layer: standard library
status: built
synonyms:
rules: XML-1, XML-2, XML-3, XML-4, XML-6
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLCreateTree

Reads XML text, and gives the number of the tree it made of it.

## Syntax

```syntax
revXMLCreateTree(<xmlText>, <strict>, <makeTree>, <sendMessages>)
```

## Description

The other `revXML` functions and commands take this number, and a node's path in the tree, such as `/list/i[2]`: names with `/` between, and a number in brackets where several nodes beside each other have the same name (without one, the first). `/` is the root. Names in paths ignore case. `/list/[1]` is the first piece of text in `list`.

When `strict` is true, text that isn't well-formed XML is an error; when it is false, it is read as well as it can be. When `makeTree` is false the text is only checked, and the result is 0. `sendMessages` must be false: the messages OpenXTalk can send while it reads aren't built yet.

An error comes back as text that begins with `xmlerr`, from this function and all the others.

Spaces that only lay the document out, between elements with no text beside them, are left out. XML is read as UTF-8, or as its first line or its byte order mark says (UTF-16, ISO-8859-1). Text outside ASCII comes back from the `revXML` functions as UTF-8 data, as in OpenXTalk: use `textDecode(it, "UTF-8")`.

A document's own entities work, but one in another file is never read, and a document whose entities stand for more than 10 million characters is refused.

A tree stays in memory until [`revXMLDeleteTree`](revXMLDeleteTree.command.md).

These are native functions in the standard library, from the `xt-xml` module: a program built without it doesn't have them.

## Examples

```xtalk
put replaceText("<list><i k='a'>One</i><i k='b'>Two</i></list>", "'", quote) into tText
put revXMLCreateTree(tText, true, true, false) into tTree
if tTree begins with "xmlerr" then answer tTree
put revXMLNodeContents(tTree, "/list/i[2]")
revXMLDeleteTree tTree
```

```output
Two
```

## Related

[`revXMLCreateTreeFromFile`](revXMLCreateTreeFromFile.function.md), [`revXMLNodeContents`](revXMLNodeContents.function.md), [`revXMLText`](revXMLText.function.md), [`revXMLDeleteTree`](revXMLDeleteTree.command.md), [`JSONToArray`](JSONToArray.function.md)
