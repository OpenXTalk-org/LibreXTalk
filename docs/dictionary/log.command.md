---
name: log
type: command
layer: engine
status: built
synonyms: logMessage
rules: LOG-1
compat: LiveCode 9.5, OpenXTalk
platforms: all
---

# log

Calls the handler named by `the logMessage`, usually your own `on log`, so a script's notes to its author can all be turned off at once.

## Syntax

```syntax
log [<value> [, <value> ...]]
set the logMessage to <handler name>
```

## Description

The logMessage is `log` to start with. Set it to another handler's name to send the notes there, or to empty, and then `log` does nothing: its values aren't even worked out. With a name that no handler on the message path has, `log` is an error.

## Examples

```xtalk
on log pNote
  put "Note:" && pNote
end log

log "starting"
set the logMessage to empty
log "not shown"
```

```output
Note: starting
```
