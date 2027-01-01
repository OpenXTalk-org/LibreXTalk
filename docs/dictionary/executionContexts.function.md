---
name: executionContexts
type: function
layer: engine
status: built
synonyms:
rules: DBG-12
compat: LiveCode, OpenXTalk
platforms: all
---

# executionContexts

The handlers that are running, and where each one is.

## Syntax

```syntax
the executionContexts
```

## Description

One line for each handler, the newest last, with the long id of its object, the handler's name, and the line of the script it is at. For a handler in a behavior's script, the behavior's long id follows.

The line before the last is the handler that called this one. Statements outside an object's script, code run by [`do`](do.command.md), and the standard library's handlers aren't listed.

## Examples

```xtalk
create button "B"
set the script of button "B" to "on a" & return & "b" & return & "end a" & return & "on b" & return & "put item -2 to -1 of line -2 of the executionContexts" & return & "end b"
send "a" to button "B"
```

```output
a,2
```

## Related

[`breakpoint`](breakpoint.command.md)
