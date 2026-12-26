---
name: textStyle
type: property
layer: object model
status: built
synonyms:
rules: STY-1, STY-3, STY-11, STY-12, STY-13, EFF-3
compat: HyperCard, LiveCode
platforms: all
---

# textStyle

How text is drawn: `plain`, or any of `bold`, `italic`, `underline`, `strikeout`, `box`, `threeDBox`, `link`, `condensed`, and `expanded`, separated by commas (read back in that order). A field has its own, and any chunk of a field's text can have its own too (STY-3): reading a chunk gives its style when the whole chunk has the same one, empty when it doesn't set one (it shows the field's), and `mixed` when it varies. Setting `empty` removes a chunk's style, so it follows its field again; `plain` does the same, except in a field with a style of its own, where the chunk stays plain. A chunk's own style replaces the field's. An unknown style is an error. Applies to: fields, and chunks of their text.

## Syntax

```syntax
the textStyle of <field>
set the textStyle of <field> to <styles>
the textStyle of <chunk> of <field>
set the textStyle of <chunk> of <field> to <value>
the textStyle[<style>] of <field>
set the textStyle[<style>] of <field> to <boolean>
```

`the textStyle["bold"]` is one style on its own, `true` or `false` (`mixed` for text that differs); setting it leaves the other styles as they are. It works for a chunk too.

The field or chunk may be a reference kept as text: `"char 1 to 5 of" && the long id of field 1`. The other style properties (`textSize`, `textFont`, `textColor`, and so on) take one too, and `select` selects its text.

`the effective textStyle` doesn't inherit: it is the object's own, or `plain` ([`effective`](effective.keyword.md)).

## Examples

```xtalk
create field "F"
put "one two" into field "F"
set the textStyle of word 2 of field "F" to "italic, bold"
put the textStyle of word 2 of field "F"
put the textStyle of field "F"
put "word 1 of" && the long id of field "F" into tRef
set the textStyle["underline"] of tRef to true
put the textStyle of tRef
```

```output
bold,italic

underline
```

## Related

[`htmlText`](htmlText.property.md), [`styledText`](styledText.property.md), [`textStyle`](textStyle.property.md), [`textFont`](textFont.property.md), [`textSize`](textSize.property.md)
