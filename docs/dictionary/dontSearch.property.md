---
name: dontSearch
type: property
layer: object model, backend
status: built
synonyms: 
rules: FLP-5
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# dontSearch

Whether `find` leaves a field out. Applies to: fields (false at first).

## Syntax

```syntax
set the dontSearch of <object> to <value>
get the dontSearch of <object>
```

## Description

With it true, [`find`](find.command.md) passes the field by, unless the search names it (`find "x" in field "Notes"`). HyperCard 2 has the same property.

## Examples

```xtalk
create stack "Try dontSearch"
go stack "Try dontSearch"
create field "One"
set the dontSearch of field "One" to true
put the dontSearch of field "One"
```

```output
true
```

## Related

[`find`](find.command.md)
