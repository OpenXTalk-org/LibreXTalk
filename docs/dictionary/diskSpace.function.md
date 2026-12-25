---
name: diskSpace
type: function
layer: engine, host
status: built
synonyms:
rules: SYS-5
compat: LiveCode, OpenXTalk
platforms: all
---

# diskSpace

How many bytes are free on the disk that holds the `defaultFolder`.

## Syntax

```syntax
the diskSpace
diskSpace()
```

## Description

Divide by `1024^2` for megabytes, or by `1024^3` for gigabytes.

It is empty when the system doesn't say, and in a web page: a browser tells a page nothing about the disk. In the native apps it is also empty while the `defaultFolder` is the page's own store.

## Examples

```xtalk norun
put the diskSpace div (1024^3) && "GB free"
```

```output
120 GB free
```

## Related

[`volumes`](volumes.function.md), [`defaultFolder`](defaultFolder.property.md)
