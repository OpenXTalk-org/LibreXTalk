---
name: urlLastRHHeaders
type: function
layer: engine, host
status: built
synonyms: libURLLastRHHeaders
rules: URL-20
compat: LiveCode, OpenXTalk
platforms: all
---

# urlLastRHHeaders

The headers a web site sent with its last reply.

## Syntax

```syntax
urlLastRHHeaders()
```

## Description

The first line is the reply's status, such as `HTTP/1.1 200 OK`. (RH stands for remote host.) In a web page, the browser shows only the headers the site lets pages read.

## Examples

```xtalk
put urlLastRHHeaders() is empty
```

```output
true
```

## Related

[`urlLastHTTPHeaders`](urlLastHTTPHeaders.function.md), [`httpHeaders`](httpHeaders.property.md)
