---
name: textShift
type: property
layer: object model
status: built
synonyms:
rules: STY-1, STY-3
compat: LiveCode
platforms: all
---

# textShift

How far a chunk of a field's text is moved up or down from the line, in pixels: negative raises it (superscript), positive lowers it (subscript). Written as `<sup>` or `<sub>` in its htmlText. Applies to: chunks of field text.

## Syntax

```syntax
the textShift of <chunk> of <field>
set the textShift of <chunk> of <field> to <value>
```

## Examples

```xtalk
create field "F"
put "x2" into field "F"
set the textShift of char 2 of field "F" to -4
put the htmlText of field "F"
```

```output
<p>x<sup>2</sup></p>
```

## Related

[`htmlText`](htmlText.property.md), [`styledText`](styledText.property.md), [`textStyle`](textStyle.property.md), [`textFont`](textFont.property.md), [`textSize`](textSize.property.md)
