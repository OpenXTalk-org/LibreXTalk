---
name: selectedLoc
type: function
layer: engine, backend
status: built
synonyms:
rules: SEL-21
compat: LiveCode, OpenXTalk
platforms: all
---

# selectedLoc

Where the selected text begins, as `x,y` on the card: the top left of its first character.

## Syntax

```syntax
the selectedLoc
selectedLoc()
```

## Description

With only a caret in a field, where that is. A scrolled field's scroll is taken away. Empty if no text is selected, and for a list field's chosen lines.

## Examples

```xtalk
create field "F"
set the rect of field "F" to 20,30,220,130
put "one two" into field "F"
select word 2 of field "F"
put the selectedLoc is within the rect of field "F"
```

```output
true
```

## Related

[`selectedText`](selectedText.function.md), [`foundLoc`](foundLoc.function.md)
