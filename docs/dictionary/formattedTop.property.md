---
name: formattedTop
type: property
layer: object model
status: built
synonyms:
rules: MSR-2
compat: LiveCode
platforms: all
---

# formattedTop

The top edge of everything visible on a card or in a group. Read-only.

## Syntax

```syntax
the formattedTop of <card or group>
```

## Description

The top of its `formattedRect`.

## Examples

```xtalk
create button "Far"
set the rect of button "Far" to "-20,10,900,60"
put the formattedTop of this card
```

```output
10
```

## Related

[`formattedRect`](formattedRect.property.md)
