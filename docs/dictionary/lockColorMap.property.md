---
name: lockColorMap
type: property
layer: engine
status: built
synonyms:
rules: LCK-9
compat: LiveCode
platforms: all
---

# lockColorMap

Remembered for scripts from the days of 256-color screens; changes nothing. The same as `lock colorMap` and `unlock colorMap`.

## Syntax

```syntax
the lockColorMap
set the lockColorMap to true | false
```

## Description

It kept images from changing the screen's table of 256 colors. Screens today have no such table, and OpenXTalk's dictionary says it has no effect on them either (LCK-9). It keeps the value it is set to.

## Examples

```xtalk
lock colorMap
put the lockColorMap
```

```output
true
```

## Related

[`lock messages`](lock-messages.command.md)
