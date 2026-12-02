---
name: htmlText
type: property
layer: object model
status: built
synonyms:
rules: STY-4, PRT-11
compat: LiveCode
platforms: all
---

# htmlText

A field's text with its styles, as HTML: one `<p>` per line, with `<b>`, `<i>`, `<u>`, `<strike>`, `<box>`, `<threedbox>`, `<condensed>`, `<expanded>`, `<sup>` and `<sub>` (for `textShift`), `<a href>` (for `linkText`), and `<font face size color bgcolor>`. Setting it replaces the text and its styles; reading also accepts `<strong>`, `<em>`, `<s>`, `<br>`, and character references, and skips other tags. A chunk of a field has an htmlText too, read and set. Stack files keep a styled field as its htmlText, so a browser shows it styled. A browser part's htmlText is a different property: the web page it shows (see [`browser`](browser.object.md)). Applies to: fields, chunks of their text, browser parts.

## Syntax

```syntax
the htmlText of <field>
set the htmlText of <field> to <html>
the htmlText of <chunk> of <field>
set the htmlText of <chunk> of <field> to <value>
```

## Examples

```xtalk
create field "F"
set the htmlText of field "F" to "<p>Hello <b>world</b></p>"
put field "F"
put the textStyle of word 2 of field "F"
put the htmlText of field "F"
```

```output
Hello world
bold
<p>Hello <b>world</b></p>
```

## Related

[`htmlText`](htmlText.property.md), [`styledText`](styledText.property.md), [`textStyle`](textStyle.property.md), [`textFont`](textFont.property.md), [`textSize`](textSize.property.md)
