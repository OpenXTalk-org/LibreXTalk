---
name: accept
type: command
layer: core syntax, host
status: built
synonyms: 
rules: SCK-1, SCK-2
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# accept

Listens for connections on a port, as a server.

## Syntax

```syntax
accept connections on port <port> with message <message>
```

## Description

Each new connection sends the message with the new socket's name, `address:port` of the other computer: `on newClient pSocket`. Read from and write to that socket as from any other. `close socket 8080` stops listening. While a program listens, `xt run` keeps running.

Datagram (UDP) sockets, `accept datagram connections`, aren't built yet and are an error.

Sockets need user level 6 (the default) and a program that has them: `xt` does, through TCP; a web page doesn't, because browsers offer no TCP connections, so there it is an error.

## Examples

```xtalk norun
accept connections on port 8080 with message "newClient"

on newClient pSocket
  read from socket pSocket until return with message "gotLine"
end newClient

on gotLine pSocket, pLine
  write "You said: " & pLine to socket pSocket
end gotLine
```

## Related

[`read`](read.command.md), [`write`](write.command.md)
