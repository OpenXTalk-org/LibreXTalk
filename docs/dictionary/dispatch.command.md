---
name: dispatch
type: command
layer: engine, object model
status: built
synonyms: dispatch function
rules: DSP-1, DSP-2, DSP-3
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

Without `to`, the message goes to `me` (or the current card outside an object's script). Afterwards `it` says what became of the message (DSP-2): `handled`; `unhandled` when no handler for it is on the message path; or `passed` when the handlers passed it off the end of the path. A `pass` on to a later handler that takes it is still `handled`. Unlike `send`, the arguments after `with` are values, not text to be read. `dispatch function` calls a function handler instead of a command (DSP-3); what it returns is in `the result`.

## Examples

```xtalk
on greet pWho
  put "hello " & pWho
end greet
on shrug
  pass shrug
end shrug
dispatch "greet" with "Ada"
put it
dispatch "nobodyHandlesThis"
put it
dispatch "shrug"
put it
function double pN
  return pN * 2
end double
dispatch function "double" with 21
put the result
```

```output
hello Ada
handled
unhandled
passed
42
```
