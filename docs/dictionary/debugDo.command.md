---
name: debugDo
type: command
layer: engine
status: built
synonyms:
rules: DBG-13
compat: LiveCode, OpenXTalk
platforms: all
---

# debugDo

Runs statements in the handler a script is paused in.

## Syntax

```syntax
debugDo <statements>
```

## Description

Like [`do`](do.command.md), but with the variables, `me`, the delimiters, and `the result` of the paused handler, so a debugger's window can show and change them. [`the debugContext`](debugContext.property.md) chooses another of the handlers that are running. What it puts in a variable stays there when the script goes on. With no script paused, it is the same as `do`.

## Examples

```xtalk
put 2 into x
debugDo "add 1 to x"
put x
```

```output
3
```

## Related

[`debugContext`](debugContext.property.md), [`breakpoint`](breakpoint.command.md), [`do`](do.command.md)
