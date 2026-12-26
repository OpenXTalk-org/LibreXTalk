---
name: unicodeLabel
type: property
layer: object model
status: built
synonyms:
rules: TXT-6
compat: LiveCode, OpenXTalk
platforms: all
---

# unicodeLabel

The `label` of an object as UTF-16 data, two bytes for most characters. Applies to: buttons, graphics, groups, stacks.

## Syntax

```syntax
the unicodeLabel of <object>
set the unicodeLabel of <object> to <data>
```

## Description

For scripts written before LiveCode 7: `text` and `label` hold every character now, so new scripts don't need this. The low byte comes first, as `uniEncode` gives it.

## Examples

```xtalk
create button "B"
set the label of button "B" to "Go"
put the number of bytes in the unicodeLabel of button "B"
```

```output
4
```

## Related

[`label.property`](label.property.md), [`uniEncode.function`](uniEncode.function.md), [`uniDecode.function`](uniDecode.function.md)
