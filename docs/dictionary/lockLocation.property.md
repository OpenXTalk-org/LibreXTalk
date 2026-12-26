---
name: lockLocation
type: property
layer: object model
status: built
synonyms: lockLoc
rules: EDM-8, GRP-6
compat: LiveCode
platforms: all
---

# lockLocation

Whether a control is kept from being moved or resized with the mouse.

## Syntax

```syntax
set the lockLocation of <control> to <true or false>
```

## Description

False at first. The arrow keys and scripts can still move it. A group whose `lockLocation` is true also keeps its rect; any other fits what it shows, with its `margins` around it, whenever one of its controls moves, changes size, or is hidden. Applies to: controls.

## Examples

```xtalk
create button "OK"
put the lockLocation of button "OK"
```

```output
false
```

## Related

[`clipsToRect`](clipsToRect.property.md), [`boundingRect`](boundingRect.property.md), [`cantSelect`](cantSelect.property.md), [`grid`](grid.property.md)
