---
name: padding
type: property
layer: object model, backend
status: built
synonyms:
rules: PAR-12 to PAR-15
compat: LiveCode, OpenXTalk
platforms: all
---

# padding

The space around the text of a line of a field, inside its border, in pixels. Applies to: lines of field text.

## Syntax

```syntax
the {effective |} padding of <chunk> of <field>
set the padding of <chunk> of <field> to {<pixels> | empty}
```

## Description

Only lines have it, not the field as a whole, as in OpenXTalk. It is from 0 to 255, empty until set, and `the effective padding` is then 0. The line's [`backgroundColor`](backColor.property.md) fills it, and its [`borderWidth`](borderWidth.property.md) stands around it; [`spaceAbove`](spaceAbove.property.md) and [`spaceBelow`](spaceBelow.property.md) are outside both. Any chunk stands for the lines it is in, and lines that differ read as `mixed`.

## Examples

```xtalk
create field "F"
put "one" & return & "a note" & return & "three" into field "F"
set the borderWidth of line 2 of field "F" to 1
set the padding of line 2 of field "F" to 6
put the padding of line 2 of field "F" && the effective padding of line 1 of field "F"
```

```output
6 0
```

## Related

[`borderWidth`](borderWidth.property.md), [`borderColor`](borderColor.property.md), [`backColor`](backColor.property.md), [`spaceAbove`](spaceAbove.property.md)
