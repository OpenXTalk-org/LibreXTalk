---
name: socketTimeoutInterval
type: property
layer: engine
status: built
synonyms: 
rules: SCK-1
compat: LiveCode
platforms: macOS, Windows, Linux, Unix
---

# socketTimeoutInterval

How long a `read from socket` waits for its data, in milliseconds.

## Syntax

```syntax
set the socketTimeoutInterval to <milliseconds>
the socketTimeoutInterval
```

## Description

The default is 10000, ten seconds. A read that waits longer is an error, and `socketTimeout` is sent.

## Examples

```xtalk
set the socketTimeoutInterval to 2000
put the socketTimeoutInterval
```

```output
2000
```
