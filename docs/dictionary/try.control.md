---
name: try
type: control
layer: core syntax, engine
status: built
synonyms:
rules:
compat: LiveCode
platforms: all
---

# try

Runs statements and catches a runtime error instead of stopping.

## Syntax

```syntax
try
  <statements>
catch [<variable>]
  <statements>
end try
```

## Description

The variable receives the error message. Errors in handlers called from the `try` block are caught too. Syntax errors in the script itself are not.

## Examples

```xtalk
try
  throw "oops"
catch e
  put "caught:" && e
end try
```

```output
caught: oops
```

## Related

[`throw`](throw.command.md)
