---
name: unicodePlainText
type: property
layer: object model
status: built
synonyms:
rules: TXT-6
compat: LiveCode, OpenXTalk
platforms: all
---

# unicodePlainText

The `text` of an object as UTF-16 data, two bytes for most characters. Applies to: fields.

## Syntax

```syntax
the unicodePlainText of <object>
```

## Description

For scripts written before LiveCode 7: `text` and `label` hold every character now, so new scripts don't need this. The low byte comes first, as `uniEncode` gives it. It can only be read; set `unicodeText` instead.

## Examples

```xtalk
create field "F"
set the text of field "F" to "Go"
put the number of bytes in the unicodePlainText of field "F"
```

```output
4
```

## Related

[`text.property`](text.property.md), [`uniEncode.function`](uniEncode.function.md), [`uniDecode.function`](uniDecode.function.md)
