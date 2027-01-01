---
name: doubleClickDelta
type: property
layer: engine, backend
status: built
synonyms: 
rules: EVT-30
compat: LiveCode, OpenXTalk
platforms: all
---

# doubleClickDelta

How near a second click must be for the two to be a double-click.

## Syntax

```syntax
the doubleClickDelta
set the doubleClickDelta to <pixels>
```

## Description

In pixels, 4 at first.

## Examples

```xtalk
put the doubleClickDelta
set the doubleClickDelta to 10
put the doubleClickDelta
```

```output
4
10
```

## Related

[`doubleClickInterval`](doubleClickInterval.property.md), [`mouseDoubleUp`](mouseDoubleUp.message.md)
