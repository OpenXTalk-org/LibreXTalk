---
name: read
type: command
layer: core syntax, host
status: built
synonyms: 
rules: SCK-1, SCK-2, STR-2, STR-6
compat: LiveCode
platforms: all
---

# read

Reads from an open file, a process, standard input, or a socket.

## Syntax

```syntax
read from file <path> [at <position>] (for <n> [chars | bytes | lines] | until <text>) [with message <message>]
read from process <command line> (for <n> [chars | bytes | lines] | until <text>) [with message <message>]
read from stdin (for <n> [chars | bytes | lines] | until <text>)
read from socket <socket> [until <text> | for <n> [chars | bytes]] [with message <message>]
```

## Description

**Files, processes, and standard input (STR-2).** What is read goes in `it`. `for 3 lines` reads three lines, each with its line break; `for 10` or `for 10 chars` ten characters; `for 10 bytes` ten bytes; `until return` up to and including the next line break; `until eof` (also `until end`, `until empty`) everything left. When the end is reached, `the result` is `eof`; otherwise it is empty. A file reads from where the last read or write stopped; `at 1` starts at the first character, `at -10` ten from the end. A file must be [`open`](open.command.md); a file or process that isn't puts `File is not open` or `Process is not open` in `the result`. Reading a process waits for it to print enough, or to end.

**Callbacks (STR-6).** With `with message`, the script goes on at once, and the message is sent with the name and the data once they are read: `on gotLine pName, pData`. A file is read at once, so its message comes as soon as nothing else is running; a process's comes when it has printed enough, while the script and others go on. This is LiveCode's way of doing slow work in the background, as sockets do.

**Sockets.**

`until return` reads up to and including the next line break; `for 10` reads ten bytes; with neither, it reads whatever has arrived. The data is binary data, as in LiveCode, which reads as text for text protocols.

Without a message, the script waits for the data and it goes in `it`. If it doesn't come within `the socketTimeoutInterval`, the read is an error that `try` can catch, and `socketTimeout` is sent. With `with message`, the script goes on at once, and when the data arrives the message is sent with the socket and the data: `on gotLine pSocket, pData` (SCK-2).

Sockets need user level 6 (the default) and a program that has them: `xt` does, through TCP; a web page doesn't, because browsers offer no TCP connections, so there it is an error.

## Examples

```xtalk norun
open file "notes.txt" for read
read from file "notes.txt" until eof
put it
close file "notes.txt"
```

```xtalk norun
open socket to "example.org:80"
write "HEAD / HTTP/1.0" & crlf & crlf to socket "example.org:80"
read from socket "example.org:80" until crlf
put it
close socket "example.org:80"
```

## Related

[`write`](write.command.md), [`accept`](accept.command.md), [`openSockets`](openSockets.function.md), [`socketTimeoutInterval`](socketTimeoutInterval.property.md), [`socketClosed`](socketClosed.message.md)
