---
name: socketTimeout
type: message
layer: host
status: built
synonyms: 
rules: SCK-2
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# socketTimeout

A read waited longer than `the socketTimeoutInterval`.

## Syntax

```syntax
on socketTimeout pSocket
```

## Description

It is sent to the object that opened the socket (or accepted it), when nothing else is running. A handler can tidy up, for example by removing the socket from a list of clients.

## Examples

```xtalk norun
on socketTimeout pSocket
  put "socketTimeout:" && pSocket
end socketTimeout
```

## Related

[`read`](read.command.md), [`accept`](accept.command.md)
