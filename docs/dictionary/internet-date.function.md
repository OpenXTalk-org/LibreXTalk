---
name: internet date
type: function
layer: engine, host
status: built
synonyms:
rules: DAT-1, DAT-6
compat: LiveCode
platforms: all
---

# internet date

The date and time now in the form internet mail uses, with the time zone.

## Syntax

```syntax
the internet date
```

## Description

For example `Sun, 29 Nov 2026 07:05:12 -0800`.

## Examples

```xtalk
put the internet date is a date
```

```output
true
```

## Related

[`date`](date.function.md), [`convert`](convert.command.md)
