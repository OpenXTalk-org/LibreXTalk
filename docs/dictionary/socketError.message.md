---
name: socketError
type: message
layer: host
status: built
synonyms: 
rules: SCK-2
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# socketError

A socket failed; the second parameter says why.

## Syntax

```syntax
on socketError pSocket, pError
```

## Description

It is sent to the object that opened the socket (or accepted it), when nothing else is running. A handler can tidy up, for example by removing the socket from a list of clients.

## Examples

```xtalk norun
on socketError pSocket, pError
  put "socketError:" && pSocket
end socketError
```

## Related

[`read`](read.command.md), [`accept`](accept.command.md)
