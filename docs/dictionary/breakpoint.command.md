---
name: breakpoint
type: command
layer: engine
status: partial
synonyms: 
rules: DBG-1, DBG-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# breakpoint

Marks a place where a debugger pauses. libreXTalk's debugger is being built: the engine can pause here, but the IDE can't show it yet, so it does nothing, as in a finished OpenXTalk program.

## Syntax

```syntax
breakpoint
```

## Examples

```xtalk
if 1 is 1 then breakpoint
put "went on"
```

```output
went on
```
