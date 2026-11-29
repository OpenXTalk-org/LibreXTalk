---
name: ask
type: command
layer: host
status: built
synonyms:
rules: DLG-1
compat: HyperCard, LiveCode
platforms: all
---

# ask

Asks for typed text, or for a place to save a file. The reply goes in `it`.

## Syntax

```syntax
ask <prompt> [with <default>]
ask file [<prompt>] [with <default name>]
```

## Description

A host with no dialogs accepts the default.

## Examples

```xtalk
ask "Your name?" with "Ada"
put it
```

```output
Ada
```

## Related

[`answer`](answer.command.md)
