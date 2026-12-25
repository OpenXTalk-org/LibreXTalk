---
name: localNames
type: function
layer: engine
status: built
synonyms: variableNames
rules: LST-2
compat: LiveCode, OpenXTalk
platforms: all
---

# localNames

The names of the running handler's variables.

## Syntax

```syntax
the localNames
the variableNames
```

## Description

`the localNames` has three lines: the handler's parameters, its variables, and the script locals it can use. `the variableNames` adds a line for the globals it declared. Names in a line are separated by commas and in alphabetical order.

## Examples

```xtalk
count 5
on count pCount
  put "x" into tLetter
  put line 1 of the localNames
  put line 2 of the localNames
end count
```

```output
pCount
tLetter
```

## Related

[`globals`](globals.function.md), [`local`](local.command.md), [`params`](params.function.md)
