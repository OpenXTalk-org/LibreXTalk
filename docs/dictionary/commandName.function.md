---
name: commandName
type: function
layer: engine, host
status: built
synonyms:
rules: SYS-9
compat: LiveCode, OpenXTalk
platforms: all
---

# commandName

The command that started the program.

## Syntax

```syntax
the commandName
commandName()
```

## Description

It is written as it was typed or as the system gave it, so it may be a whole path or only a name. In `xt` it is the command for `xt` itself, not the script's file.

It is empty in a web page, which no command starts. OpenXTalk also gives empty in its IDE; the native IDE here gives the app's own command.

## Examples

```xtalk norun
set the itemDelimiter to "/"
put the last item of the commandName
```

```output
xt
```

## Related

[`commandArguments`](commandArguments.function.md), [`processID`](processID.function.md)
