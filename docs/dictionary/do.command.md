---
name: do
type: command
layer: engine, host
status: built
synonyms:
rules: DO-1
compat: HyperCard, LiveCode
platforms: all
---

# do

Runs xTalk statements as if written in the current handler; or, with `as`, a script in a shell.

## Syntax

```syntax
do <statements>
do <script> as <shell>
```

## Description

`do` without `as` sees and changes the handler's variables, `me`, and parameters; a syntax error is a runtime error `try` can catch, and it can't define handlers. With `as shell` (or `sh`, `bash`, `zsh`, `dash`, `ksh`, `fish`, `csh`, `tcsh`, `powershell`, `pwsh`, `cmd`), the script runs in that shell while only this script pauses; the output goes in `it` and the exit status in `the result`. Shells are denied unless the host allows them.

## Examples

```xtalk
put 2 into x
do "add 3 to x" & return & "put x * 10"
```

```output
50
```

```xtalk norun
do "uname -m" as shell
put it
```

## Related

[`value`](value.function.md), [`shell`](shell.function.md)
