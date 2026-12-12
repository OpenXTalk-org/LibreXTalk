---
name: answer
type: command
layer: host
status: built
synonyms:
rules: DLG-1, DLG-2, DLG-9, HST-1 to HST-3, STA-20
compat: HyperCard, LiveCode
platforms: all
---

# answer

Shows a message with buttons, or a dialog to choose a file, folder, color, or effect. The choice goes in `it`.

## Syntax

```syntax
answer [<icon>] <prompt> [with <button> [or <button> ...]] [titled <title>] [as sheet]
answer file [<prompt>] [with <folder>] [of type <type> [or <type> ...]]
answer files [<prompt>] [with <folder>] [of type <type> [or <type> ...]]
answer folder [<prompt>]
answer directory [<prompt>]
answer color [with <default>]
answer effect
answer record
```

## Description

`answer files` lets the person pick several files and puts their paths in `it`, one a line; a host that can pick only one gives a list of one, as the browser page does for now (DLG-9). A native app shows the system's dialogs and gives full paths (STA-5). On macOS a native app shows the message itself as the system's alert, the first button the default (STA-20). Every file picked may then be read and written by the script (URL-3). `answer directory` is the same as `answer folder`.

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
