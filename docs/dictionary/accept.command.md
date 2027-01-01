---
name: accept
type: command
layer: core syntax, host
status: built
synonyms: 
rules: SCK-1, SCK-2, SCK-6
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# accept

Listens for connections on a port, as a server.

## Syntax

```syntax
accept [datagram] connections on port <port> with message <message>
```

## Description

Each new connection sends the message with the new socket's name, `address:port` of the other computer: `on newClient pSocket`. Read from and write to that socket as from any other. `close socket 8080` stops listening. While a program listens, `xt run` keeps running.

`it` is the port. For port 0 the system picks a free one, so `it` tells which.

`accept datagram connections` takes datagrams (UDP): single messages with no connection, which may be lost on the way or arrive in another order. Each one sends the message with the sender's `address:port` and its contents: `on gotDatagram pSocket, pData`. Writing to that socket answers the sender (SCK-6).

Accepting secure connections isn't built yet.

Sockets need user level 6 (the default) and a program that has them: `xt` does, through TCP and UDP; a web page doesn't, because browsers offer no TCP connections, so there it is an error.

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
