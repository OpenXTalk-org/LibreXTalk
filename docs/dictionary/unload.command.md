---
name: unload
type: command
layer: core syntax, engine, host
status: built
synonyms:
rules: URL-18
compat: LiveCode, OpenXTalk
platforms: all
---

# unload

Forgets a loaded web address, or stops one on its way.

## Syntax

```syntax
unload [url] <address>
```

## Description

Frees the memory of an address that [`load`](load.command.md) keeps. One still coming, or a file still being sent or saved, is stopped, and its message isn't sent. `the result` is "can't find url" if there is no such address.

## Examples

```xtalk
unload url "https://example.org/news.txt"
put the result
```

```output
can't find url
```

## Related

[`load`](load.command.md), [`cachedURLs`](cachedURLs.function.md)
