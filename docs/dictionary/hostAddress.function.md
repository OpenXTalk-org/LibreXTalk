---
name: hostAddress
type: function
layer: engine, host
status: built
synonyms:
rules: SCK-5
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# hostAddress

The address this computer has on a socket.

## Syntax

```syntax
hostAddress(<socket>)
the hostAddress of <socket>
```

## Description

A computer may have several addresses, one for each network it is on; this is the one the socket uses. For a socket that isn't open it is `not an open socket`.

## Examples

```xtalk norun
open socket to "example.org:80"
put hostAddress("example.org:80")
```

## Related

[`peerAddress`](peerAddress.function.md), [`openSockets`](openSockets.function.md)
