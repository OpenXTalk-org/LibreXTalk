---
name: breakpoint
type: command
layer: engine
status: built
synonyms: 
rules: DBG-1, DBG-3, DBG-16
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# breakpoint

Pauses the script here and opens the Debugger, in the IDE. In a standalone, a player, and `xt` it does nothing, so a stack shipped with one left in still runs.

A click beside a line number in the Script Editor does the same without changing the script. `if x > 3 then breakpoint` pauses only when it matters.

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
