---
name: read
type: command
layer: core syntax, host
status: built
synonyms: 
rules: SCK-1, SCK-2
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# read

Reads data that has arrived on a socket.

## Syntax

```syntax
read from socket <socket> [until <text> | for <n> [chars | bytes]] [with message <message>]
```

## Description

`until return` reads up to and including the next line break; `for 10` reads ten bytes; with neither, it reads whatever has arrived. The data is binary data, as in LiveCode, which reads as text for text protocols.

Without a message, the script waits for the data and it goes in `it`. If it doesn't come within `the socketTimeoutInterval`, the read is an error that `try` can catch, and `socketTimeout` is sent. With `with message`, the script goes on at once, and when the data arrives the message is sent with the socket and the data: `on gotLine pSocket, pData` (SCK-2).

Sockets need user level 6 (the default) and a program that has them: `xt` does, through TCP; a web page doesn't, because browsers offer no TCP connections, so there it is an error.

## Examples

```xtalk norun
open socket to "example.org:80"
write "HEAD / HTTP/1.0" & crlf & crlf to socket "example.org:80"
read from socket "example.org:80" until crlf
put it
close socket "example.org:80"
```

## Related

[`write`](write.command.md), [`accept`](accept.command.md), [`openSockets`](openSockets.function.md), [`socketTimeoutInterval`](socketTimeoutInterval.property.md), [`socketClosed`](socketClosed.message.md)
