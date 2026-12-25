---
name: commandNames
type: function
layer: engine
status: built
synonyms: functionNames, propertyNames, constantNames
rules: LST-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# commandNames

The commands, functions, properties, or constants the engine itself knows, one per line, in alphabetical order: what an IDE's script editor colors, or a script checks before using a word.

## Syntax

```syntax
the commandNames
the functionNames
the propertyNames
the constantNames
```

## Description

- `the commandNames`: the built-in commands, such as `put` and `go`, with the control words (`if`, `repeat`, `exit`) and declarations (`global`, `local`), in lowercase, as OXT-Beyond lists them.
- `the functionNames`: the built-in functions, including those read with `the`, such as `the mouseH`, and the standard library's.
- `the propertyNames`: the properties of the built-in kinds of object, and those of the engine, such as `the itemDelimiter`.
- `the constantNames`: the constants, such as `tab` and `pi`. As in OpenXTalk, the cursors' names are there too, though here such a word stands for itself.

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
