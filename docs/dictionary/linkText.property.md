---
name: linkText
type: property
layer: object model
status: built
synonyms:
rules: STY-1, STY-3
compat: LiveCode
platforms: all
---

# linkText

The link of a chunk of a field's text: what it points to, kept with the text and written as `<a href>` in its htmlText. Applies to: chunks of field text.

## Syntax

```syntax
the linkText of <chunk> of <field>
set the linkText of <chunk> of <field> to <value>
```

## Examples

```xtalk
create field "F"
put "see the docs" into field "F"
set the linkText of word 3 of field "F" to "https://example.com"
put the htmlText of field "F"
```

```output
<p>see the <a href="https://example.com">docs</a></p>
```

## Related

[`htmlText`](htmlText.property.md), [`styledText`](styledText.property.md), [`textStyle`](textStyle.property.md), [`textFont`](textFont.property.md), [`textSize`](textSize.property.md)
