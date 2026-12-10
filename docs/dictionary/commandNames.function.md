---
name: commandNames
type: function
layer: engine
status: built
synonyms: functionNames, propertyNames
rules: LST-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# commandNames

The commands, functions, or properties the engine itself knows, one per line, in alphabetical order: what an IDE's script editor colors, or a script checks before using a word.

## Syntax

```syntax
the commandNames
the functionNames
the propertyNames
```

## Description

- `the commandNames`: the built-in commands, such as `put` and `go`, with the control words (`if`, `repeat`, `exit`) and declarations (`global`, `local`), in lowercase, as OXT-Beyond lists them.
- `the functionNames`: the built-in functions, including those read with `the`, such as `the mouseH`, and the standard library's.
- `the propertyNames`: the properties of the built-in kinds of object.

Handlers a stack defines are not in them. Each may also be called as a function: `commandNames()`.

## Examples

```xtalk
put "go" is among the lines of the commandNames
put "abs" is among the lines of the functionNames
put "rect" is among the lines of the propertyNames
```

```output
true
true
true
```

## Related

[`globals`](globals.function.md)
