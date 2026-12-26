---
name: breakpoint
type: command
layer: engine
status: partial
synonyms: 
rules: DBG-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# breakpoint

Marks a place where a debugger would pause. libreXTalk has no debugger yet, so it does nothing, as in a finished OpenXTalk program.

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
