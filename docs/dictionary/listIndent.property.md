---
name: listIndent
type: property
layer: object model, backend
status: built
synonyms:
rules: PAR-7 to PAR-11
compat: LiveCode, OpenXTalk
platforms: all
---

# listIndent

How many pixels in each depth of a list a line of a field stands. Applies to: lines of field text.

## Syntax

```syntax
the {effective |} listIndent of <chunk> of <field>
set the listIndent of <chunk> of <field> to {<pixels> | empty}
```

## Description

It is empty until set, and the line is then 24 pixels in for each [`listDepth`](listDepth.property.md). The text starts that far in, and the bullet or number one step before it; the line's [`leftIndent`](leftIndent.property.md) moves both. A line given a listIndent without a [`listStyle`](listStyle.property.md) becomes a `disc` one.

As in OpenXTalk, it shares its place with the line's [`firstIndent`](firstIndent.property.md): setting it takes the firstIndent away, and setting the firstIndent of a line with a listIndent changes both. A firstIndent alone does nothing to a line in a list.

## Examples

```xtalk
create field "F"
put "one" & return & "two" into field "F"
set the listStyle of line 1 to 2 of field "F" to "square"
set the listIndent of line 1 to 2 of field "F" to 40
put the listIndent of line 1 of field "F"
```

```output
40
```

## Related

[`listStyle`](listStyle.property.md), [`listDepth`](listDepth.property.md), [`firstIndent`](firstIndent.property.md), [`leftIndent`](leftIndent.property.md)
