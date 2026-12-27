---
name: shell
type: function
layer: engine, host
status: built
synonyms:
rules:
compat: LiveCode
platforms: macOS, Linux, Unix, Windows
---

# shell

Runs a shell command, waits for it, and gives its output.

## Syntax

```syntax
shell(<command>)
```

## Description

The command gets the environment variables as scripts left them: `put "/my/bin:" & $PATH into $PATH` adds a folder of commands (see [`$`](dollar.keyword.md)). Standard error is discarded (add `2>&1` to see it). `the result` is the exit status. Shell access is denied unless the host allows it: the `xt` prompt does, `xt run` needs `--allow-shell`, the libreXTalk app does once the person turns on File > Allow Shell Commands (see [`xtAllowShell`](xtAllowShell.function.md)), and web pages never do.

## Examples

```xtalk norun
put shell("echo hi")
```

```output
hi
```

## Related

[`do`](do.command.md), [`xtAllowShell`](xtAllowShell.function.md)
