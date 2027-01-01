---
name: accept
type: command
layer: core syntax, host
status: built
synonyms: 
rules: SCK-1, SCK-2, SCK-6 to SCK-8
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# accept

Listens for connections on a port, as a server.

## Syntax

```syntax
accept [datagram] connections on port <port> with message <message>
accept secure connections on port <port> with message <message> using certificate <file> and key <file>
```

## Description

Each new connection sends the message with the new socket's name, `address:port` of the other computer: `on newClient pSocket`. Read from and write to that socket as from any other. `close socket 8080` stops listening. While a program listens, `xt run` keeps running.

`it` is the port. For port 0 the system picks a free one, so `it` tells which. If the port can't be had, `it` is empty and `the result` says why.

`accept datagram connections` takes datagrams (UDP): single messages with no connection, which may be lost on the way or arrive in another order. Each one sends the message with the sender's `address:port` and its contents: `on gotDatagram pSocket, pData`. Writing to that socket answers the sender (SCK-6).

`accept secure connections` is for a server whose connections are encrypted (TLS), as `https` is (SCK-7). The two files, as text (PEM), hold the server's certificate, with the ones that vouch for it after it, and its private key. The message comes once the connection is secure; someone who gives up before that is never heard of. This form is libreXTalk's own.

Sockets need user level 6 (the default) and a program that has them: `xt` and the native app do; a web page doesn't, because browsers offer no TCP connections, so there it is an error.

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
