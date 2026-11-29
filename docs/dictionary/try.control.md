---
name: try
type: control
layer: core syntax, engine
status: built
synonyms:
rules: CTL-14
compat: LiveCode
platforms: all
---

# try

Runs statements and catches a runtime error instead of stopping.

## Syntax

```syntax
try
  <statements>
[catch [<variable>]
  <statements>]
[finally
  <statements>]
end try
```

## Description

The variable receives the error message. Errors in handlers called from the `try` block are caught too. Syntax errors in the script itself are not.

Both parts are optional, as in LiveCode (CTL-14). With no `catch`, an error in the block is ignored. The `finally` statements run after the block, or after the `catch` statements, when they end normally. Provisional: `exit`, `return`, or an error raised in the `catch` statements skip them.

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

```xtalk
try
  throw "ignored"
finally
  put "cleaned up"
end try
```

```output
cleaned up
```

## Related

[`throw`](throw.command.md)
