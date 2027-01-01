---
name: urlErrorData
type: function
layer: engine, host
status: built
synonyms: libURLErrorData
rules: URL-18
compat: LiveCode, OpenXTalk
platforms: all
---

# urlErrorData

Why a web address in the background failed.

## Syntax

```syntax
urlErrorData(<address>)
```

## Description

"error" and the reason, and after it, on the next lines, what the site sent with it, if anything.

## Examples

```xtalk
put urlErrorData("https://example.org/") is empty
```

```output
true
```

## Related

[`load`](load.command.md), [`URLStatus`](URLStatus.function.md)
