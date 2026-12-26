---
name: openProcessIDs
type: function
layer: engine, host
status: built
synonyms:
rules: SYS-8
compat: LiveCode, OpenXTalk
platforms: all
---

# openProcessIDs

The system's numbers for the processes opened with `open process`, one per line, in the order of `the openProcesses`.

## Syntax

```syntax
the openProcessIDs
openProcessIDs()
```

## Description

A process that has ended has the number 0 and stays in the list until `close process`. The number is that of the shell the command line runs in, which on most systems becomes the command itself.

It is empty where there are no processes, as in a web page and the native apps.

## Examples

```xtalk
put "[" & the openProcessIDs & "]"
```

```output
[]
```

## Related

[`openProcesses`](openProcesses.function.md), [`processID`](processID.function.md), [`open`](open.command.md), [`kill`](kill.command.md)
