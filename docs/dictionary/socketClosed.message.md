---
name: socketClosed
type: message
layer: host
status: built
synonyms: 
rules: SCK-2
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# socketClosed

A socket was closed by the other computer.

## Syntax

```syntax
on socketClosed pSocket
```

## Description

It is sent to the object that opened the socket (or accepted it), when nothing else is running. A handler can tidy up, for example by removing the socket from a list of clients.

## Examples

```xtalk norun
on socketClosed pSocket
  put "socketClosed:" && pSocket
end socketClosed
```

## Related

[`read`](read.command.md), [`accept`](accept.command.md)
