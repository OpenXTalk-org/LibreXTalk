---
name: write
type: command
layer: core syntax, host
status: built
synonyms: 
rules: SCK-1
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# write

Sends data on a socket.

## Syntax

```syntax
write <data> to socket <socket> [with message <message>]
```

## Description

Text whose characters all fit in one byte is sent one byte each; other text is sent as UTF-8; binary data is sent as it is. With `with message`, the message is sent with the socket's name once the data has been sent. The word is a command only when `to socket` follows, so a handler named `write` still works.

Sockets need user level 6 (the default) and a program that has them: `xt` does, through TCP; a web page doesn't, because browsers offer no TCP connections, so there it is an error.

## Examples

```xtalk norun
write "ping" & return to socket "127.0.0.1:8080"
```

## Related

[`read`](read.command.md)
