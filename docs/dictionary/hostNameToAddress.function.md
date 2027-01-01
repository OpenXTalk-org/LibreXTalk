---
name: hostNameToAddress
type: function
layer: engine, host
status: built
synonyms:
rules: SCK-5
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# hostNameToAddress

The addresses of a computer, from its name.

## Syntax

```syntax
hostNameToAddress(<name> [, <message>])
the hostNameToAddress of <name>
```

## Description

The addresses come one a line, the IPv4 ones (`93.184.215.14`) before the IPv6 ones. For a name that isn't found it is empty, and `the result` says why.

With a message, the function gives empty, and the message is sent to the object whose script asked, with the addresses. The lookup itself still happens at once; only the answer comes later.

It asks the network, so it needs user level 6 (the default) and a program that has sockets, as `xt` and the native app do. In a web page it is empty, and `the result` says so.

## Examples

```xtalk norun
put hostNameToAddress("localhost")
```

```output
127.0.0.1
::1
```

## Related

[`hostAddressToName`](hostAddressToName.function.md), [`hostName`](hostName.function.md), [`peerAddress`](peerAddress.function.md), [`open`](open.command.md)
