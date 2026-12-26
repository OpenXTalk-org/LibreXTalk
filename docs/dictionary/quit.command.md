---
name: quit
type: command
layer: engine, host
status: partial
synonyms:
rules: QIT-1
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# quit

Ends the program: every running script stops, and the program closes.

## Syntax

```syntax
quit
quit <exitCode>
```

## Description

Nothing after `quit` runs, in the handler or in the ones that called it. Run with `xt run`, the program ends with the exit code (0 when none is given), so a shell script can tell what happened. A native app made from a stack ends; the IDE as a native app does what its Quit does, so it asks first when stacks have unsaved changes (the exit code isn't used in either). A web page can't close itself, so there the scripts stop and the page asks whether to reload, which starts again; with Not Now the stacks stay open and still work.

The exit code must be a whole number. The `shutdownRequest` and `shutdown` messages that LiveCode sends first aren't sent yet.

## Examples

```xtalk
on finish
  put "done"
  quit
  put "never shown"
end finish
finish
```

```output
done
```

## Related

[`exit`](exit.command.md)
