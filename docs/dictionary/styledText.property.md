---
name: styledText
type: property
layer: object model
status: built
synonyms:
rules: STY-5
compat: LiveCode
platforms: all
---

# styledText

A field's text with its styles, as an array: one entry per paragraph (line), keys 1 to n. Each paragraph holds `runs`, its style runs in order, keys 1 to n; each run holds its `text` and its `style`, an array of what the run sets: `textFont`, `textSize`, `textColor`, `backgroundColor`, `linkText`, `textShift`, and `textStyle`, an array of style names each `true`. Setting it replaces the field's text and styles; a paragraph may also give plain `text` instead of `runs`. As remembered from LiveCode's documentation; paragraph styles are not kept yet. Applies to: fields.

## Syntax

```syntax
the styledText of <field>
set the styledText of <field> to <array>
```

## Examples

```xtalk
create field "F"
set the htmlText of field "F" to "<p>Hello <b>world</b></p>"
put the styledText of field "F" into tStyled
put tStyled[1]["runs"][2]["text"]
put the keys of tStyled[1]["runs"][2]["style"]["textStyle"]
```

```output
world
bold
```

## Related

[`htmlText`](htmlText.property.md), [`textStyle`](textStyle.property.md)
