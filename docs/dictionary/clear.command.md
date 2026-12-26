---
name: clear
type: command
layer: object model
status: built
synonyms: 
rules: SEL-20
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# clear

Deletes what is selected, without putting it on the clipboard: the selected objects, or the selected text of a field.

## Syntax

```syntax
clear
clear <object>
```

## Description

`clear button 1` is the same as `delete button 1`. To keep what is deleted for pasting, use [`cut`](cut.command.md).

## Examples

```xtalk
create button "Old"
select button "Old"
clear
put there is a button "Old"
```

```output
false
```

## Related

[`cut`](cut.command.md), [`delete`](delete.command.md)
