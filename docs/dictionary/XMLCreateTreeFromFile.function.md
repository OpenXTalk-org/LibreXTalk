---
name: XMLCreateTreeFromFile
type: function
layer: standard library
status: built
synonyms: revXMLCreateTreeFromFile
rules: XML-1
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLCreateTreeFromFile

Reads an XML file as `XMLCreateTree` reads text.

## Syntax

```syntax
XMLCreateTreeFromFile(<file>, <strict>, <makeTree>, <sendMessages>)
```

## Description

The other parameters, and what it gives, are those of [`XMLCreateTree`](XMLCreateTree.function.md). A file that can't be read gives an error that begins with `xmlerr`.

## Examples

```xtalk norun
put XMLCreateTreeFromFile("books.xml", true, true, false) into tTree
if tTree begins with "xmlerr" then answer tTree
```

## Related

[`XMLCreateTree`](XMLCreateTree.function.md)
