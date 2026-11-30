---
name: openSockets
type: function
layer: engine, host
status: built
synonyms: 
rules: SCK-1
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# openSockets

The open sockets, one per line, and the ports being listened on.

## Syntax

```syntax
the openSockets
```

## Description

A socket's name is the `host:port` text it was opened with, or the other computer's `address:port` for one that `accept` took. A listening port is its number. Where there are no sockets, it is empty.

## Examples

```xtalk
put the openSockets is empty
```

```output
true
```
