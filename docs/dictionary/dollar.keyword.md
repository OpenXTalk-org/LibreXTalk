---
name: $
type: keyword
layer: core syntax, engine, host
status: built
synonyms:
rules: ENV-1, ENV-2, ENV-3, ENV-4
compat: MetaCard, LiveCode, OpenXTalk (observed in OXT-Beyond 9.7.1, 2026-12-27)
platforms: all
---

# $

Marks an environment variable, such as `$PATH`, or a word of the command line, such as `$1`.

## Syntax

```syntax
$<name>
$<number>
```

## Description

The system gives every program environment variables: `$PATH` has the folders where it looks for commands, `$HOME` your home folder. Here each is a global variable, in every handler, with no `global` line. Capitals don't matter. One that isn't set is empty.

You can change them, and make new ones, as any variable. What a script starts from then on gets them: [`shell`](shell.function.md), `do ... as`, `open process`, and `launch`. So a folder of your own is added with `put "/my/bin:" & $PATH into $PATH`. The change lasts until the program quits, and reaches no other program that is running. Putting `empty` into one leaves it set, with nothing in it; `delete variable` takes it away.

`$0` is the command that started the program, and `$1`, `$2`, and so on are the words after it, as [`commandArguments`](commandArguments.function.md) gives them.

In the libreXTalk app, a stack that isn't allowed to run shell commands sees only the plain ones (`$PATH`, `$HOME`, `$USER`, `$LANG`, and a few more), as others may hold passwords. If you allow them while it is open, it sees the rest the next time you start it. An app opened from the Finder gets a short `$PATH` from macOS, so the libreXTalk app adds the folders of Homebrew (`/opt/homebrew/bin` on Apple Silicon, `/usr/local/bin` on Intel) and MacPorts at the end, if they are there; the system's own commands are still found first. A web page has none, though a script can still set its own.

## Examples

```xtalk
put "Ada" into $MY_NAME
put $my_name
put "[" & $NOT_SET & "]"
```

```output
Ada
[]
```

```xtalk norun
put "/opt/homebrew/bin:" & $PATH into $PATH
put shell("which git")
```

## Related

[`shell`](shell.function.md), [`commandArguments`](commandArguments.function.md), [`global`](global.command.md)
