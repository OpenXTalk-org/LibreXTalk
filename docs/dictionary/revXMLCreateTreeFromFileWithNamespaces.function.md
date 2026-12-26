---
name: revXMLCreateTreeFromFileWithNamespaces
type: function
layer: standard library
status: built
synonyms:
rules: XML-1
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLCreateTreeFromFileWithNamespaces

Reads an XML file as `revXMLCreateTreeWithNamespaces` reads text.

## Syntax

```syntax
revXMLCreateTreeFromFileWithNamespaces(<file>, <strict>, <makeTree>, <sendMessages>)
```

## Description

The other parameters, and what it gives, are those of [`revXMLCreateTreeWithNamespaces`](revXMLCreateTreeWithNamespaces.function.md). A file that can't be read gives an error that begins with `xmlerr`.

## Examples

```xtalk norun
put revXMLCreateTreeFromFileWithNamespaces("books.xml", true, true, false) into tTree
if tTree begins with "xmlerr" then answer tTree
```

## Related

[`revXMLCreateTreeWithNamespaces`](revXMLCreateTreeWithNamespaces.function.md)
