---
name: cachedURLs
type: function
layer: engine, host
status: built
synonyms: cachedURL
rules: URL-17
compat: LiveCode, OpenXTalk
platforms: all
---

# cachedURLs

The web addresses that have been loaded, one a line.

## Syntax

```syntax
the cachedURLs
cachedURLs()
```

## Description

Only those [`load`](load.command.md) has brought completely; one that failed, or is still coming, isn't there.

## Examples

```xtalk
put the cachedURLs is empty
```

```output
true
```

## Related

[`load`](load.command.md), [`unload`](unload.command.md), [`URLStatus`](URLStatus.function.md)
