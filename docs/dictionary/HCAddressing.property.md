---
name: HCAddressing
type: property
layer: object model
status: built
synonyms:
rules: OBJ-31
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

It is false for new stacks. An imported OpenXTalk or LiveCode stack keeps its setting.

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
put the short name of field 1
set the HCAddressing of this stack to true
put the short name of field 1
put the name of card field 1
```

```output
On card
On background
card field "On card"
```

## Related

[`background`](background.object.md)
