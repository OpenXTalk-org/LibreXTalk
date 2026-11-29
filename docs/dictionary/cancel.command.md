---
name: cancel
type: command
layer: engine
status: built
synonyms:
rules: TMR-3
compat: LiveCode
platforms: all
---

# cancel

Cancels a message sent `in` some time, by its id.

## Syntax

```syntax
cancel <messageId>
```

## Description

Cancelling a message already sent, or an unknown id, is not an error.

## Examples

```xtalk
set the script of this card to "on ping; put pong; end ping"
send ping to this card in 5 seconds
cancel the result
put the number of lines of the pendingMessages
```

```output
0
```

## Related

[`send`](send.command.md), [`pendingMessages`](pendingMessages.function.md)
