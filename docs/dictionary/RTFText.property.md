---
name: RTFText
type: property
layer: object model
status: built
synonyms:
rules: STY-6
compat: LiveCode
platforms: all
---

# RTFText

A field's text with its styles as Rich Text Format, for exchanging styled text with word processors. Fonts, sizes, styles, colors, shifts, and links are kept; reading skips pictures, page layout, headers, and the like. Text that isn't RTF is an error. Applies to: fields, chunks of their text.

## Syntax

```syntax
the RTFText of <field>
set the RTFText of <field> to <text>
the RTFText of <chunk> of <field>
set the RTFText of <chunk> of <field> to <text>
```

## Examples

```xtalk
create field "F"
set the htmlText of field "F" to "<p>Hello <b>world</b></p>"
put the RTFText of field "F" into tRTF
set the htmlText of field "F" to empty
set the RTFText of field "F" to tRTF
put the htmlText of field "F"
```

```output
<p>Hello <b>world</b></p>
```

## Related

[`htmlText`](htmlText.property.md), [`styledText`](styledText.property.md), [`textStyle`](textStyle.property.md)
