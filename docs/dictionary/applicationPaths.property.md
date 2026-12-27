---
name: applicationPaths
type: property
layer: engine, host
status: built
synonyms:
rules: ENV-6
compat: OpenXION
platforms: all
---

# applicationPaths

The folders where [`applicationPath`](applicationPath.function.md) looks for programs, one on each line.

## Syntax

```syntax
the applicationPaths
set the applicationPaths to <folders>
```

## Description

Until a script sets it, it has the folders of [`$PATH`](dollar.keyword.md) and then the system's own for applications, those that exist. Once set, only the folders in it are looked in, and `$PATH` no longer counts; `~/` at the start is your home folder. Set it to empty to go back.

In a web page it is empty until it is set.

## Examples

```xtalk
set the applicationPaths to "/opt/tools" & return & "~/bin"
put line 2 of the applicationPaths
```

```output
~/bin
```

## Related

[`applicationPath`](applicationPath.function.md)
