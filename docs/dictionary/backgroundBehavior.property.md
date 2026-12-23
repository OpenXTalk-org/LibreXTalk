---
name: backgroundBehavior
type: property
layer: object model
status: built
synonyms: bgBehavior
rules: OBJ-33, SYN-4
compat: LiveCode
platforms: all
---

# backgroundBehavior

Whether a group is a background. Applies to: groups.


`bgBehavior` is its short form, as in OpenXTalk (SYN-4).
## Syntax

```syntax
the backgroundBehavior of <group>
set the backgroundBehavior of <group> to <value>
```

## Description

A background is shared, gets messages after the card, and goes on new cards by itself. Setting it to false leaves the group shared.

## Examples

```xtalk
create group "Nav"
set the backgroundBehavior of group "Nav" to true
put the short name of this background
```

```output
Nav
```

## Related

[`background`](background.object.md), [`sharedBehavior`](sharedBehavior.property.md)
