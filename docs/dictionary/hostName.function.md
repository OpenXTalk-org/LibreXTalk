---
name: hostName
type: function
layer: engine, host
status: built
synonyms:
rules: SYS-7
compat: LiveCode, OpenXTalk
platforms: all
---

# hostName

The name of this computer on its network.

## Syntax

```syntax
the hostName
hostName()
```

## Description

It is the name the computer has for itself; libreXTalk looks nothing up on the network for it.

It is empty in a web page: a browser keeps the computer's name from a page.

## Examples

```xtalk norun
put the hostName
```

```output
my-computer.local
```

## Related

[`machine`](machine.function.md), [`processID`](processID.function.md)
