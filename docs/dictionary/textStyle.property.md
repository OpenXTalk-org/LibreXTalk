---
name: textStyle
type: property
layer: object model
status: built
synonyms:
rules: STY-1, STY-3, EFF-3
compat: HyperCard, LiveCode
platforms: all
---

# textStyle

How text is drawn: `plain`, or any of `bold`, `italic`, `underline`, `strikeout`, `box`, `threeDBox`, `link`, `condensed`, and `expanded`, separated by commas (read back in that order). A field has its own, and any chunk of a field's text can have its own too (STY-3): reading a chunk gives its style when the whole chunk has the same one, empty when it doesn't set one (it shows the field's), and `mixed` when it varies. Setting `plain` removes a chunk's style. An unknown style is an error. Applies to: fields, and chunks of their text.

## Syntax

```syntax
the textStyle of <field>
set the textStyle of <field> to <styles>
the textStyle of <chunk> of <field>
set the textStyle of <chunk> of <field> to <value>
```

`the effective textStyle` doesn't inherit: it is the object's own, or `plain` ([`effective`](effective.keyword.md)).

## Examples

```xtalk
create field "F"
put "one two" into field "F"
set the textStyle of word 2 of field "F" to "italic, bold"
put the textStyle of word 2 of field "F"
put the textStyle of field "F"
```

```output
bold,italic

```

## Related

[`htmlText`](htmlText.property.md), [`styledText`](styledText.property.md), [`textStyle`](textStyle.property.md), [`textFont`](textFont.property.md), [`textSize`](textSize.property.md)
