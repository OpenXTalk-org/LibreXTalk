---
name: write
type: command
layer: core syntax, host
status: built
synonyms: 
rules: SCK-1, STR-2, STR-6
compat: LiveCode
platforms: all
---

# write

Writes to an open file, a process, standard output or error, or a socket.

## Syntax

```syntax
write <data> to file <path> [at <position> | at end | at eof] [with message <message>]
write <data> to process <command line> [with message <message>]
write <data> to stdout | stderr
write <data> to socket <socket> [with message <message>]
```

## Description

A file must be [`open`](open.command.md) for `write`, `append`, or `update`; writing goes where the last read or write stopped, over what is there, or `at` a position (from 1, or from -1 at the end), or `at end`. A file opened for `append` always adds to the end. Nothing reaches the disk until [`close`](close.command.md) `file`. Text is written as UTF-8 unless the file was opened `binary`. A process must be open for `write` or `update`. `stdout` and `stderr` are the program's standard output and error: `xt` writes them as they are, and a web page shows them where `put` does. A failure puts the reason in `the result` (STR-2). With `with message`, the message is sent with the name once written (STR-6).

**Sockets.**

Text whose characters all fit in one byte is sent one byte each; other text is sent as UTF-8; binary data is sent as it is. With `with message`, the message is sent with the socket's name once the data has been sent. The word is a command only when `to socket` follows, so a handler named `write` still works.

Sockets need user level 6 (the default) and a program that has them: `xt` does, through TCP; a web page doesn't, because browsers offer no TCP connections, so there it is an error.

## Examples

```xtalk norun
write "Done." & return to stdout
```

```xtalk norun
write "ping" & return to socket "127.0.0.1:8080"
```

## Related

[`read`](read.command.md)
