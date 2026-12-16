---
name: idleRate
type: property
layer: engine
status: built
synonyms:
rules: IDL-2
compat: LiveCode, OpenXTalk
platforms: all
---

# idleRate

How many milliseconds pass between `idle` messages. 200 at first; at least 1.

## Syntax

```syntax
set the idleRate to <milliseconds>
the idleRate
```

## Examples

```xtalk
set the idleRate to 50
put the idleRate
```

```output
50
```

## Related

[`idle`](idle.message.md), [`idleTicks`](idleTicks.property.md)
