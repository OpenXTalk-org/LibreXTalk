---
name: ask
type: command
layer: host
status: built
synonyms:
rules: DLG-1, DLG-7, STA-20
compat: HyperCard, LiveCode
platforms: all
---

# ask

Asks for typed text, or for a place to save a file. The reply goes in `it`.

## Syntax

```syntax
ask [<icon>] <prompt> [with <default>] [titled <title>] [as sheet]
ask file [<prompt>] [with <default name>]
```

## Description

`as sheet` at the end is read and set aside: the host shows the dialog its usual way (DLG-7).

A host with no dialogs accepts the default.

On macOS a native app shows it as the system's alert, with a text field, OK, and Cancel (STA-20).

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
