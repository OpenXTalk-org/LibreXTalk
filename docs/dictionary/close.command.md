---
name: close
type: command
layer: object model
status: built
synonyms:
rules: WIN-3, STR-1, STR-3
compat: LiveCode
platforms: all
---

# close

Closes a stack's window. The stack stays in memory and gets `closeStack`.

## Syntax

```syntax
close stack <stack>
close socket <socket>
close file <path>
close process <command line>
```

## Description

The close button in a window asks `closeStackRequest` first; this command closes directly.

`close file` writes back what was written to a file [`open`](open.command.md)ed for `write`, `append`, or `update`, and closes it; a file that isn't open puts `File is not open` in `the result`. `close process` closes the pipes to a process: it sees the end of its input, and may go on running (STR-1, STR-3).

`close socket s` closes a connection; a port number stops `accept` listening on it (SCK-1).

## Examples

```xtalk
create stack "Other"
close stack "Other"
put the openStacks
```

```output
Untitled
```

## Related

[`closeStack`](closeStack.message.md), [`closeStackRequest`](closeStackRequest.message.md)
