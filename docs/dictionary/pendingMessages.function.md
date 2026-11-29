---
name: pendingMessages
type: function
layer: engine
status: built
synonyms:
rules: TMR-4
compat: LiveCode
platforms: all
---

# pendingMessages

The messages sent `in` some time that are still waiting: `id,seconds from now,message,target`, soonest first.

## Syntax

```syntax
the pendingMessages
```

## Examples

```xtalk
set the script of this card to "on ping; end ping"
send ping to this card in 2 seconds
put item 3 of the pendingMessages
```

```output
ping
```

## Related

[`send`](send.command.md), [`cancel`](cancel.command.md)
