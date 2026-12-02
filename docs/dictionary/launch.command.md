---
name: launch
type: command
layer: core syntax, host
status: built
synonyms:
rules: STR-5
compat: HyperCard, LiveCode
platforms: macOS, Windows, Linux, Unix
---

# launch

Starts another program, opens a document in the program that opens it, or opens a web address in the browser, and goes on without waiting for it.

## Syntax

```syntax
launch <program>
launch document <file> [with <program>]
launch url <address> [with <program>]
launch <file> with <program>
```

## Description

On macOS an application bundle (`/Applications/TextEdit.app`) opens with `open -a`; `launch document` uses the system's choice of program (`open` on macOS, `start` on Windows, `xdg-open` on Linux) unless `with` names one. A program that can't be started puts the reason in `the result`. Needs what processes need: user level 6 and the program's permission for shell commands; a web page can't launch programs. The word is a command only when something follows it, so a handler named `launch` still works.

## Examples

```xtalk norun
launch document "~/Documents/notes.txt"
launch url "https://example.org"
```

## Related

[`open`](open.command.md)
