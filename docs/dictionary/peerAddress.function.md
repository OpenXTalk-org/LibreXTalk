---
name: peerAddress
type: function
layer: engine, host
status: built
synonyms:
rules: SCK-5
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# peerAddress

The address of the computer at the other end of a socket.

## Syntax

```syntax
peerAddress(<socket>)
the peerAddress of <socket>
```

## Description

For a socket that isn't open it is `not an open socket`.

## Examples

```xtalk norun
on newClient pSocket
  put peerAddress(pSocket) & return after field "Visitors"
end newClient
```

## Related

[`hostAddress`](hostAddress.function.md), [`accept`](accept.command.md)
