---
name: kill
type: command
layer: core syntax, host
status: built
synonyms:
rules: STR-3
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# kill

Stops a process started with `open process`.

## Syntax

```syntax
kill [<signal>] process <command line>
```

## Description

The signal is a number or a name, as the `kill` program takes them: `TERM` (the default) asks the process to stop, `9` or `KILL` stops it at once. On Windows every signal stops it. The process stays in `the openProcesses` until it is [`close`](close.command.md)d. A process that isn't open puts `Process is not open` in `the result`. Needs what processes need: user level 6 and the program's permission for shell commands. The word is a command only when `process` follows, so a handler named `kill` still works.

## Examples

```xtalk norun
open process "sleep 100" for neither
kill 9 process "sleep 100"
```

## Related

[`open`](open.command.md), [`openProcesses`](openProcesses.function.md)
