---
name: scrollbarWidth
type: property
layer: object model, backend
status: built
synonyms: 
rules: FLP-1, SCL-4
compat: LiveCode, OpenXTalk
platforms: all
---

# scrollbarWidth

How thick a field's scrollbars are, in pixels. Applies to: fields and groups (20 at first, as in OpenXTalk).

## Syntax

```syntax
set the scrollbarWidth of <object> to <value>
get the scrollbarWidth of <object>
```

## Description

Once set (a stack imported from OpenXTalk has it), the page draws the field's scrollbars itself, that thick, in the theme's colors, since a browser's own scrollbars can't be sized; common values are 14, 16, 18, 20, and 24. Until then the system's own scrollbars show. A group with 0 scrolls, by the wheel too, with no scrollbar to see (SCL-4). Browsers without WebKit's scrollbar styling (Firefox) keep theirs.

## Examples

```xtalk
create stack "Try scrollbarWidth"
go stack "Try scrollbarWidth"
create field "One"
set the scrollbarWidth of field "One" to 16
put the scrollbarWidth of field "One"
```

```output
16
```

## Related

[`vScrollbar`](vScrollbar.property.md)
