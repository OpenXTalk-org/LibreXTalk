---
name: textDirection
type: property
layer: object model, backend
status: built
synonyms: 
rules: FLP-4
compat: LiveCode, OpenXTalk
platforms: all
---

# textDirection

Which way a field's text runs: `auto` (as at first), `ltr`, or `rtl`. Applies to: fields.

## Syntax

```syntax
set the textDirection of <object> to <value>
get the textDirection of <object>
```

## Description

`auto` follows the text itself, as the browser does; `rtl` runs it right to left, for Arabic and Hebrew.

## Examples

```xtalk
create stack "Try textDirection"
go stack "Try textDirection"
create field "One"
set the textDirection of field "One" to "rtl"
put the textDirection of field "One"
```

```output
rtl
```

## Related

[`textAlign`](textAlign.property.md)
