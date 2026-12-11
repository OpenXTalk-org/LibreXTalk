---
name: call
type: command
layer: engine, object model
status: built
rules: CAL-1
compat: LiveCode
platforms: all
---

# call

Runs a handler of another object as if it were the caller's own: `me` is the object called, but `the target` and the default stack stay as they were.

## Syntax

```syntax
call <message> [of <object>]
```

## Description

The message is the handler's name and then its arguments, read as `send` reads them. Without `of`, it is the handler on `me`'s message path. The handler's value is put in `the result`.

A handler that passes the message ends quietly. With no handler for it on the object's message path, `call` is an error. `call` doesn't say whether the message was handled: use [`dispatch`](dispatch.command.md), which puts `handled`, `unhandled`, or `passed` in `it`.

This is how OpenXTalk runs it (OXT-Beyond 9.7.1, observed 2026-12-11). `call ... in` isn't OpenXTalk's form, and isn't read as one here.

## Examples

```xtalk
create button "Helper"
set the script of button "Helper" to "function twice p" & return & "return p * 2" & return & "end twice" & return & "on double p" & return & "return twice(p)" & return & "end double"
call "double 21" of button "Helper"
put the result
```

```output
42
```

## Related

[`send`](send.command.md), [`dispatch`](dispatch.command.md), [`pass`](pass.command.md)
