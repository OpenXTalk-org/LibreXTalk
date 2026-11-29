---
name: effective
type: keyword
layer: object model, host
status: built
synonyms:
rules: THM-1, THM-4
compat: LiveCode
platforms: all
---

# effective

`the effective` color of an object: its own if set, else inherited; and `the effective stackAppearance`: light or dark.

## Syntax

```syntax
the effective <color property> of <object>
the effective stackAppearance of <object>
```

## Description

Colors inherit along the object, its groups, its card, the card's background, then the stack. A part on a background goes from the background to the stack.

## Examples

```xtalk
create button "B"
set the backColor of this card to "navy"
put the effective backColor of button "B"
put the effective stackAppearance of button "B"
```

```output
navy
light
```

## Related

[`backColor`](backColor.property.md), [`stackAppearance`](stackAppearance.property.md)
