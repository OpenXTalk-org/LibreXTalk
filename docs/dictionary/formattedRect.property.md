---
name: formattedRect
type: property
layer: object model
status: built
synonyms:
rules: MSR-2
compat: LiveCode
platforms: all
---

# formattedRect

The rectangle around everything visible on a card or in a group. Read-only.

## Syntax

```syntax
the formattedRect of <card or group>
```

## Description

Controls can be outside the window, so this can be bigger than the card's `rect`. A group's includes its margins. For an empty card it is the point at the card's middle.

## Examples

```xtalk
create button "Far"
set the rect of button "Far" to "-20,10,900,60"
put the formattedRect of this card
```

```output
-20,10,900,60
```

## Related

[`rect`](rect.property.md), [`formattedWidth`](formattedWidth.property.md), [`formattedHeight`](formattedHeight.property.md), [`scroll`](scroll.property.md)
