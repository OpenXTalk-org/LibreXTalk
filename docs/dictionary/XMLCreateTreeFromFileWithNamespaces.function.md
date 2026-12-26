---
name: XMLCreateTreeFromFileWithNamespaces
type: function
layer: standard library
status: built
synonyms: revXMLCreateTreeFromFileWithNamespaces
rules: XML-1
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLCreateTreeFromFileWithNamespaces

Reads an XML file as `XMLCreateTreeWithNamespaces` reads text.

## Syntax

```syntax
XMLCreateTreeFromFileWithNamespaces(<file>, <strict>, <makeTree>, <sendMessages>)
```

## Description

The other parameters, and what it gives, are those of [`XMLCreateTreeWithNamespaces`](XMLCreateTreeWithNamespaces.function.md). A file that can't be read gives an error that begins with `xmlerr`.

## Examples

```xtalk norun
put XMLCreateTreeFromFileWithNamespaces("books.xml", true, true, false) into tTree
if tTree begins with "xmlerr" then answer tTree
```

## Related

[`XMLCreateTreeWithNamespaces`](XMLCreateTreeWithNamespaces.function.md)
