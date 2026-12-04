---
name: scroll
type: property
layer: object model
status: built
synonyms:
rules: WIN-15, SCL-2
compat: HyperCard
platforms: all
---

# scroll

How far something is scrolled: for a stack, the point of the card at the top left of its window; for a field, the pixels its text is scrolled down. Applies to: stacks, fields.

## Syntax

```syntax
the scroll of card window
set the scroll of card window to <x>,<y>
set the scroll of <field> to <pixels>
```

## Description

When controls reach past the window's edges, scrolling shows them, as in HyperCard. `card window` (or `cd window`) is the current stack, and `the scroll of stack "x"` works too. A window never scrolls past the outermost visible control: a larger value stops there. Places on the card don't change, so `the mouseLoc` and a control's `rect` still agree. The scroll isn't saved with the stack.

A field's `scroll` is the same as its `vScroll`.

## Examples

```xtalk
create button "Far"
set the rect of button "Far" to "-20,10,900,60"
set the rect of card window to "100,100,400,300"
set the scroll of card window to 250,0
put the scroll of card window
```

```output
250,0
```

## Related

[`formattedRect`](formattedRect.property.md)
