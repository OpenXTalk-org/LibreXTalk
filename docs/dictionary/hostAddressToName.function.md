---
name: hostAddressToName
type: function
layer: engine, host
status: built
synonyms:
rules: SCK-5
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# hostAddressToName

The name of a computer, from its address.

## Syntax

```syntax
hostAddressToName(<address>)
the hostAddressToName of <address>
```

## Description

The reverse of [`hostNameToAddress`](hostNameToAddress.function.md). Many addresses have no name; then it is empty, and `the result` says why. Whoever owns an address chooses its name, so don't take it as proof of who they are.

It asks the network, and can take some seconds.

## Examples

```xtalk norun
put hostAddressToName("127.0.0.1")
```

```output
localhost
```

## Related

[`hostNameToAddress`](hostNameToAddress.function.md), [`peerAddress`](peerAddress.function.md)
