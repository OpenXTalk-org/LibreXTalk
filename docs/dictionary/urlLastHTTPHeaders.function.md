---
name: urlLastHTTPHeaders
type: function
layer: engine, host
status: built
synonyms: libURLLastHTTPHeaders
rules: URL-20
compat: LiveCode, OpenXTalk
platforms: all
---

# urlLastHTTPHeaders

The httpHeaders sent with the last request.

## Syntax

```syntax
urlLastHTTPHeaders()
```

## Description

What `the httpHeaders` were at that moment; the usual headers, which every request has, aren't included.

## Examples

```xtalk
put urlLastHTTPHeaders() is empty
```

```output
true
```

## Related

[`urlLastRHHeaders`](urlLastRHHeaders.function.md), [`httpHeaders`](httpHeaders.property.md)
