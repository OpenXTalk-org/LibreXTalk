---
name: metadata
type: property
layer: engine
status: built
synonyms:
rules: STY-22
compat: LiveCode, OpenXTalk
platforms: all
---

# metadata

Text a script keeps with part of a field, never shown.

## Syntax

```syntax
the metadata of <chunk> of <field>
set the metadata of <chunk> of <field> to <text>
```

## Description

It stays with its characters while the text around them changes, and is copied and saved with them. Empty takes it off.

A whole line has one of its own, apart from its characters': `the metadata of line 2 of field 1` is the line's, `the metadata of char 1 to -1 of line 2 of field 1` its characters'. Of characters that differ, it is the first one's; of lines that differ, empty.

In [`htmlText`](htmlText.property.md) it is `<span metadata="...">`, or a `metadata` in a line's `<p>`. In [`styledText`](styledText.property.md) it is an element of the run or the paragraph, beside its `style`.

## Examples

```xtalk
create field "Info"
put "ben is five" into field "Info"
set the metadata of word 1 of field "Info" to "name"
repeat with i = 1 to the number of words of field "Info"
  if the metadata of word i of field "Info" is "name" then put word i of field "Info"
end repeat
```

```output
ben
```

## Related

[`htmlText`](htmlText.property.md), [`styledText`](styledText.property.md)
