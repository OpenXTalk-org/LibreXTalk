---
name: centuryCutoff
type: property
layer: object model
status: built
synonyms:
rules: DAT-12
compat: LiveCode, OpenXTalk
platforms: all
---

# centuryCutoff

The last two-digit year that is in the 2000s: 35 at first.

## Syntax

```syntax
the centuryCutoff
set the centuryCutoff to <year>
```

## Description

With 35, a date's year 35 is 2035 and 36 is 1936. `convert` and `sort ... dateTime` use it.

## Examples

```xtalk
set the centuryCutoff to 50
put "1/2/40" into tDate
convert tDate to dateItems
put item 1 of tDate
```

```output
2040
```

## Related

[`convert.command`](convert.command.md)
