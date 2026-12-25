---
name: send
type: command
layer: object model, engine
status: built
synonyms:
rules: TMR-1, TMR-2, TMR-5, SYN-2, HND-30, HND-31, HND-32
compat: HyperCard, LiveCode
platforms: all
---

# send

Sends a message to an object now, or later.

## Syntax

```syntax
send <message>
send <message> to <object>
send <message> to <object> in <amount> [seconds | ticks | milliseconds | microseconds]
send <message> to HyperCard
```

## Description

Without `to`, the message goes to the object whose handler sends it, as OpenXTalk's dictionary has it (HND-31).

`send "show menuBar" to HyperCard` is HyperCard's way past a stack's own handler of a command to the built-in one. Built-in commands aren't on libreXTalk's message path, so it runs the message as `do` would (HND-30).

A message that nothing on the target's message path handles, but that is a statement, runs as one with the target as `me` (HND-32), as in OpenXTalk: `send "get playNote(5)" to button "Piano" in 1 second` calls the function in that button's script.

The message may carry parameters after its name, separated by commas. With `in`, the message is queued and its id goes in `the result`; `run` reports the engine idle until it is due.

## Examples

```xtalk
create button "B"
set the script of button "B" to "on greet who; put hello && who; end greet"
send "greet Ada" to button "B"
send "greet Grace" to button "B" in 1 tick
put "first"
```

```output
hello Ada
first
hello Grace
```

## Related

[`cancel`](cancel.command.md), [`pendingMessages`](pendingMessages.function.md), [`pass`](pass.command.md)
