---
name: wait
type: command
layer: core syntax, engine
status: built
synonyms:
rules: CTL-10, CTL-14, SYN-2
compat: HyperCard, LiveCode
platforms: all
---

# wait

Pauses the script: for a time, or until or while a condition holds. The host keeps running.

## Syntax

```syntax
wait <amount> [ticks | seconds | milliseconds | microseconds]
wait until <condition>
wait while <condition>
```

## Description

LiveCode's `with messages` may follow any form (CTL-14): while the script waits, the person's clicks and keys, and other events, run their handlers; the wait still lasts its time, and `wait until` and `wait while` check their condition again after each. Without it, events wait until the script is done, as in LiveCode (CTL-10).

Ticks (a sixtieth of a second) are the default unit.
Each unit has OpenXTalk's short and singular forms: `tick`, `second`, `secs`, `sec`, `millisecond`, `millisecs`, `millisec`, `ms` (SYN-2). Microseconds (`microsecond`, `microsecs`, `microsec`) are libreXTalk's own, to match `the microseconds`.

## Examples

```xtalk
wait 2 ticks
put "done"
```

```output
done
```

## Related

[`send`](send.command.md)
