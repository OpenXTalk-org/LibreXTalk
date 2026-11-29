---
name: answer
type: command
layer: host
status: built
synonyms:
rules: DLG-1, DLG-2, HST-1 to HST-3
compat: HyperCard, LiveCode
platforms: all
---

# answer

Shows a message with buttons, or a dialog to choose a file, folder, color, or effect. The choice goes in `it`.

## Syntax

```syntax
answer [<icon>] <prompt> [with <button> [or <button> ...]] [titled <title>] [as sheet]
answer file [<prompt>] [with <folder>] [of type <type> [or <type> ...]]
answer folder [<prompt>]
answer color [with <default>]
answer effect
answer record
```

## Description

`titled <title>` and `as sheet` are read and set aside: the host shows the dialog its own way (DLG-7, DLG-8). The icon word (`warning`, `information`, `question`, or `error`) is set aside too (DLG-5).

Each is a host call, so it can finish later: the script waits without blocking the host. Cancelling a dialog leaves `it` empty and sets `the result` to Cancel. A host with no dialogs picks the first button and cancels the choosing dialogs.

## Examples

```xtalk
answer "Sure?" with "Yes" or "No"
put it
answer file "Open which?"
put "[" & it & "]" && the result
```

```output
Yes
[] Cancel
```

## Related

[`ask`](ask.command.md)
