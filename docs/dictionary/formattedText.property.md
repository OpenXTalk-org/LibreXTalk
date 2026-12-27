---
name: formattedText
type: property
layer: object model, backend
status: built
synonyms:
rules: TXT-9
compat: LiveCode, OpenXTalk
platforms: all
---

# formattedText

A field's text with a line end wherever a line wraps in it. Applies to: fields.

## Syntax

```syntax
the formattedText of <field>
set the formattedText of <field> to <text>
```

## Description

Each row on the screen ends with a return, and each real return is two, so programs that don't wrap text show it as the field does. Setting it goes the other way: two returns become one, and a single one a space. Under the `xt` command line, which draws nothing, the wrapping is estimated.

Not yet: a chunk's, and the bullets of a list.

## Examples

```xtalk
create field "Letter"
set the formattedText of field "Letter" to "Dear" & return & "reader" & return & return & "Hello"
put the text of field "Letter"
```

```output
Dear reader
Hello
```

## Related

[`formattedHeight`](formattedHeight.property.md), [`text`](text.property.md)
