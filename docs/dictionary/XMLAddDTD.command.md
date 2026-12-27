---
name: XMLAddDTD
type: command
layer: standard library
status: built
synonyms: revXMLAddDTD
rules: XML-9
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLAddDTD

Puts a Document Type Definition into a tree, in place of any it has.

## Syntax

```syntax
XMLAddDTD <tree>, <DTD>
```

## Description

`DTD` is the declarations, or a whole `<!DOCTYPE ...>`. It is written with the document by [`XMLText`](XMLText.function.md), and [`XMLValidateDTD`](XMLValidateDTD.function.md) with an empty DTD uses it. `the result` begins with `xmlerr` if the DTD can't be read; the tree is then as it was.

## Examples

```xtalk
put XMLCreateTree("<a/>", true, true, false) into tTree
XMLAddDTD tTree, "<!ELEMENT a EMPTY>"
put XMLValidateDTD(tTree, empty) is empty
```

```output
true
```

## Related

[`XMLValidateDTD`](XMLValidateDTD.function.md)
