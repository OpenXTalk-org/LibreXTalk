---
name: answer
type: command
layer: host
status: built
synonyms:
rules: DLG-1, DLG-2, DLG-5, DLG-4, DLG-9 to DLG-11, HST-1 to HST-3, STA-20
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
answer file [<prompt>] [with <folder>] with type <types> [or type <types> ...]
answer file [<prompt>] [with <folder>] with filter <filters>
answer folder [<prompt>]
answer directory [<prompt>]
answer program [<prompt>] [with <folder>]
answer color [with <default>]
answer effect
answer record
```

## Description

`answer files` lets the person pick several files and puts their paths in `it`, one a line; a host that can pick only one gives a list of one, as the browser page does for now (DLG-9). A native app shows the system's dialogs and gives full paths (STA-5). On macOS a native app shows the message itself as the system's alert, the first button the default (STA-20). Every file picked may then be read and written by the script (URL-3). `answer directory` is the same as `answer folder`.

`of type` takes extensions, or classic Mac types such as `TEXT`. `with type`, as in OpenXTalk, takes a name, the extensions, and the Mac types, as `"Pictures|png,gif|PNGf"`; `with filter` takes the older `"Pictures,*.png;*.gif"`. Either may have several, a line each. The dialogs have no menu to choose a type from, so they offer the files of all of them together, and every file if one of them is `*` (DLG-11).

`answer program` lets the person pick a program and puts its path in `it` (DLG-10). In the native app on macOS it offers only applications (`.app` bundles), starting in Applications; on Windows, `.exe`, `.com`, `.bat`, and `.cmd` files, starting in Program Files; on Linux, any file, starting in `/usr/bin`. The browser page can't see the computer's programs, so there it says so and cancels. The script isn't given the right to read or write the program's files. HyperCard 2 used the same words to pick a program on the network to send Apple events to; libreXTalk keeps the words, and gives the path of a program on this computer, which `launch` and `shell` can use.

`titled <title>` and `as sheet` are read and set aside: the host shows the dialog its own way (DLG-7, DLG-8).

`error`, `warning`, `information`, and `question` before the prompt show a picture beside it (DLG-5): MetaCard's 996, 995, 997, and 998, the same that OpenXTalk has under those numbers. The page shows them in its own dialogs. The native app on macOS shows the system's alert with the system's own pictures: a stop sign, a caution sign, a note, and a question mark. The terminal shows none.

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
