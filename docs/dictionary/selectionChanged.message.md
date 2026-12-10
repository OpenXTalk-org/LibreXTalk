---
name: selectionChanged
type: message
layer: backend
status: partial
synonyms: mouseRelease
rules: LFD-4
compat: LiveCode, OpenXTalk
platforms: all
---

# selectionChanged

Sent to a [list field](listBehavior.property.md) when a click has chosen its lines, before `mouseUp`. With `mouseRelease`: sent instead of `mouseUp` when a list field is clicked below its last line.

## Syntax

```syntax
on selectionChanged
on mouseRelease pButton
```

## Description

In LiveCode, `selectionChanged` is also sent when the person selects text in a field, and `mouseRelease` when the mouse is let go outside the control it pressed; libreXTalk sends them only for list fields so far.

## Examples

```xtalk
on selectionChanged
  put the selectedText of me into field "Chosen"
end selectionChanged
```

## Related

[`listBehavior`](listBehavior.property.md), [`mouseUp`](mouseUp.message.md)
