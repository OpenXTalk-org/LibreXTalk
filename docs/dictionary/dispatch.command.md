---
name: dispatch
type: command
layer: engine, object model
status: built
synonyms: dispatch function
rules: DSP-1
compat: LiveCode
platforms: all
---

# dispatch

Sends a message along an object's message path, without an error when nothing handles it, and with arguments as values.

## Syntax

```syntax
dispatch [function | command] <message> [to <object>] [with <value>, ...]
```

## Description

Without `to`, the message goes to `me` (or the current card outside an object's script). Afterwards `it` is `handled` or `unhandled`. Unlike `send`, the arguments after `with` are values, not text to be read.

## Examples

```xtalk
on greet pWho
  put "hello " & pWho
end greet
dispatch "greet" with "Ada"
put it
dispatch "nobodyHandlesThis"
put it
```

```output
hello Ada
handled
unhandled
```
