---
name: XMLValidateDTD
type: function
layer: standard library
status: built
synonyms: revXMLValidateDTD
rules: XML-9
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLValidateDTD

Checks whether a tree fits a Document Type Definition, which says what elements and attributes may be where.

## Syntax

```syntax
XMLValidateDTD(<tree>, <DTD>)
```

## Description

Empty if it fits. Otherwise the first line begins with `xmlerr`, and each line after it says one thing that is wrong, up to 100. `DTD` is the declarations, or a whole `<!DOCTYPE ...>`; if it is empty, the document's own DTD is used. Parts of a DTD in other files are never read.

## Examples

```xtalk
put XMLCreateTree("<list><note/></list>", true, true, false) into tTree
put XMLValidateDTD(tTree, "<!ELEMENT list (item+)> <!ELEMENT item EMPTY> <!ELEMENT note EMPTY>")
```

```output
xmlerr, the document doesn't fit its DTD
list: it has note, but must have (item+)
```

## Related

[`XMLAddDTD`](XMLAddDTD.command.md)
