---
name: lockText
type: property
layer: object model
status: built
synonyms:
rules: LFD-5, TL-26
compat: HyperCard, LiveCode
platforms: all
---

# lockText

Whether a field's text can't be typed into. Applies to: fields.

## Syntax

```syntax
the lockText of <object>
set the lockText of <object> to <value>
```

## Description

A new field is unlocked. The Tools palette's Label Field and List Field come locked, and setting a field's [`listBehavior`](listBehavior.property.md) to true locks it. To unlock one, clear `lockText` in the Inspector, or set it to false.

## Examples

```xtalk
create field "F"
put the lockText of field "F"
```

```output
false
```
