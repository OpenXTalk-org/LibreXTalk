---
name: wait
type: command
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# wait

Pauses the script: for a time, or until or while a condition holds. The host keeps running.

## Syntax

```syntax
wait <amount> [ticks | seconds | milliseconds]
wait until <condition>
wait while <condition>
```

## Description

LiveCode's `with messages` may follow any form; it changes nothing, because events are always handled while a script waits (CTL-10).

Ticks (a sixtieth of a second) are the default unit.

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
