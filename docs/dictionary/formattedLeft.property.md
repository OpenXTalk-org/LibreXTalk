---
name: formattedLeft
type: property
layer: object model
status: built
synonyms:
rules: MSR-2
compat: LiveCode
platforms: all
---

# formattedLeft

The left edge of everything visible on a card or in a group. Read-only.

## Syntax

```syntax
the formattedLeft of <card or group>
```

## Description

The left of its `formattedRect`.

## Examples

```xtalk
create button "Far"
set the rect of button "Far" to "-20,10,900,60"
put the formattedLeft of this card
```

```output
-20
```

## Related

[`formattedRect`](formattedRect.property.md)
