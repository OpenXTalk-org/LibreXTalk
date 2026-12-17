---
name: shadowOffset
type: property
layer: object model
status: built
synonyms:
rules: PRT-18
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# shadowOffset

How far a control's flat shadow falls from it, in pixels. Applies to: every control.

## Syntax

```syntax
the shadowOffset of <object>
set the shadowOffset of <object> to <value>
```

## Description

4 unless set; a negative offset puts the shadow up and left (PRT-18). Only a control whose [`shadow`](shadow.property.md) is true has one; at 0 none shows.

## Examples

```xtalk
create field "F"
set the shadow of field "F" to true
set the shadowOffset of field "F" to -3
put the shadowOffset of field "F"
```

```output
-3
```

## Related

[`shadow`](shadow.property.md), [`shadowColor`](shadowColor.property.md)
