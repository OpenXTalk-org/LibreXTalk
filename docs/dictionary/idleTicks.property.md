---
name: idleTicks
type: property
layer: engine
status: built
synonyms:
rules: IDL-2
compat: LiveCode, OpenXTalk
platforms: all
---

# idleTicks

`the idleRate` in ticks, sixtieths of a second: 12 at first. Setting one sets the other.

## Syntax

```syntax
set the idleTicks to <ticks>
the idleTicks
```

## Examples

```xtalk
set the idleTicks to 30
put the idleRate
```

```output
500
```

## Related

[`idle`](idle.message.md), [`idleRate`](idleRate.property.md)
