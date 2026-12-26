---
name: revXMLCreateTreeFromFile
type: function
layer: standard library
status: built
synonyms:
rules: XML-1
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLCreateTreeFromFile

Reads an XML file as `revXMLCreateTree` reads text.

## Syntax

```syntax
revXMLCreateTreeFromFile(<file>, <strict>, <makeTree>, <sendMessages>)
```

## Description

The other parameters, and what it gives, are those of [`revXMLCreateTree`](revXMLCreateTree.function.md). A file that can't be read gives an error that begins with `xmlerr`.

## Examples

```xtalk norun
put revXMLCreateTreeFromFile("books.xml", true, true, false) into tTree
if tTree begins with "xmlerr" then answer tTree
```

## Related

[`revXMLCreateTree`](revXMLCreateTree.function.md)
