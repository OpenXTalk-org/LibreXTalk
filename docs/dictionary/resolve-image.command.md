---
name: resolve image
type: command
layer: core syntax, standard library
status: partial
synonyms:
helpers: xtResolveImage
rules: IMG-8
compat: LiveCode, OpenXTalk
platforms: all
---

# resolve image

Finds the image that an icon's id or name means for an object.

## Syntax

```syntax
resolve image id <id> relative to <object>
resolve image <name> relative to <object>
```

## Description

Puts the image's long id into `it`, or empty when there is none. The object's own stack is searched first, then the other open stacks, as for a button's [`icon`](icon.property.md).

## Examples

```xtalk
create image "Star"
create button "B"
resolve image "Star" relative to button "B"
put it is the long id of image "Star"
resolve image id 99999 relative to button "B"
put it is empty
```

```output
true
true
```

## Related

[`icon`](icon.property.md)
