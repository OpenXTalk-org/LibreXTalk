---
name: hideConsoleWindows
type: property
layer: engine, backend
status: partial
synonyms: 
rules: SET-8
compat: LiveCode, OpenXTalk
platforms: all
---

# hideConsoleWindows

Whether programs a script starts on Windows open without a console window.

## Syntax

```syntax
the hideConsoleWindows
set the hideConsoleWindows to true | false
```

## Description

Kept for scripts that set it, with no effect yet. False at first.

## Examples

```xtalk
set the hideConsoleWindows to true
put the hideConsoleWindows
```

```output
true
```

## Related

[`shell`](shell.function.md)
