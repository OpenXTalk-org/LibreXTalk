---
name: HCAddressing
type: property
layer: object model
status: built
synonyms:
rules: BTN-6, OBJ-31, OBJ-43, HCW-1
compat: LiveCode
platforms: all
---

# HCAddressing

Whether scripts refer to a stack's controls as in HyperCard. Applies to: stacks.

When it is true:

- `field 1` and `field "Notes"` mean a background field, and any other control, such as `button 1`, means one on the card. Write `card field 1` or `bg button 1` for the others.
- `the number of fields` counts the background's fields.
- The name and id of a control start with `card` or `bkgnd`, except the short forms.
- The style of a menu button is `popup`.
- A default button is drawn with HyperCard's ring rather than the accent fill (BTN-6; libreXTalk's own use of it, maintainer 2026-12-11).

It is false for new stacks, and true for stacks imported from HyperCard. An imported OpenXTalk or LiveCode stack keeps its setting.

## Syntax

```syntax
the HCAddressing of <stack>
set the HCAddressing of <stack> to <value>
```

## Examples

```xtalk
create background
create field "On card"
create field "On background" in this background
put the number of fields
set the HCAddressing of this stack to true
put the number of fields
put the name of card field 1
```

```output
2
1
card field "On card"
```

## Related

[`background`](background.object.md)

Scripts of a stack with `HCAddressing` on may also name a variable with a chunk word, as HyperCard read words by where they stand: `go cd LINE` and `put card field LINE` use the variable `LINE` when nothing after it could make it a chunk (the end of the line, `of`, `into`, `then`, an operator) (HCW-1). `line 2 of x` is still a chunk. OpenXTalk reserves the chunk words, so other stacks keep that rule. Imported HyperCard stacks have `HCAddressing` on.
