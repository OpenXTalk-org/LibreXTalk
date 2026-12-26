---
name: listStyle
type: property
layer: object model, backend
status: built
synonyms:
rules: PAR-7 to PAR-11
compat: LiveCode, OpenXTalk
platforms: all
---

# listStyle

The bullet or number drawn before a line of a field, which makes the line part of a list. Applies to: lines of field text.

## Syntax

```syntax
the {effective |} listStyle of <chunk> of <field>
set the listStyle of <chunk> of <field> to {<style> | empty}
```

## Description

A style is one of:

- `disc` (•), `circle` (◦), or `square` (▪);
- `decimal` (1.), `lower latin` (a.), `upper latin` (A.), `lower roman` (i.), or `upper roman` (I.);
- `skip`, for a line indented with the list but without a marker or a number of its own.

The markers aren't part of the field's text, and are numbered as the text changes. A line that isn't in a list ends it, and so does another style at the same depth; a deeper line ([`listDepth`](listDepth.property.md)) starts a list inside, after which the outer one goes on counting. Any chunk stands for the lines it is in; lines that differ read as `mixed`. Setting it to empty takes the line out of its list.

Lists are saved with the stack, and are in the field's `htmlText` as `<ul>` and `<ol>`, and in its `styledText` and `RTFText`; its `markdownText` has only the text. As with [`firstIndent`](firstIndent.property.md), a new line takes the settings of the line before it.

## Examples

```xtalk
create field "F"
put "milk" & return & "eggs" & return & "bread" into field "F"
set the listStyle of line 1 to 2 of field "F" to "decimal"
put the listStyle of line 1 of field "F" && the listStyle of line 1 to 3 of field "F"
put the htmlText of line 1 of field "F"
```

```output
decimal mixed
<ol type="1">
<li>
<p>milk</p>
</li>
</ol>
```

## Related

[`listDepth`](listDepth.property.md), [`listIndent`](listIndent.property.md), [`listIndex`](listIndex.property.md), [`leftIndent`](leftIndent.property.md)
