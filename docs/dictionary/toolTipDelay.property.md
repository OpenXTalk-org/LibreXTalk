---
name: toolTipDelay
type: property
layer: engine, backend
status: built
synonyms:
rules: TIP-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# toolTipDelay

How long the mouse rests on a control before its tool tip shows.

## Syntax

```syntax
the toolTipDelay
set the toolTipDelay to <milliseconds>
```

## Description

In milliseconds, 500 at first. The mouse has to be still for that long. With 0, no tool tips are shown.

## Examples

```xtalk
set the toolTipDelay to 200
put the toolTipDelay
```

```output
200
```

## Related

[`toolTip`](toolTip.property.md)
