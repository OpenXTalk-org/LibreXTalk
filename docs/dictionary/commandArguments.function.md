---
name: commandArguments
type: function
layer: engine, host
status: built
synonyms:
rules: SYS-9
compat: LiveCode, OpenXTalk
platforms: all
---

# commandArguments

What followed the command that started the program: an array numbered from 1, or one of them.

## Syntax

```syntax
the commandArguments
commandArguments(<number>)
the commandArguments of <number>
```

## Description

In `xt` they are what follows the script's file: `xt run hello.xt -v "two words"` gives the script `-v` and `two words`. `xt`'s own options, such as `--allow-shell`, are left out wherever they stand. In a native app they are the app's own.

A number with no argument gives empty. There are none in a web page and at the prompt.

## Examples

```xtalk
put the number of elements of the commandArguments
put "[" & commandArguments(1) & "]"
```

```output
0
[]
```

## Related

[`commandName`](commandName.function.md)
