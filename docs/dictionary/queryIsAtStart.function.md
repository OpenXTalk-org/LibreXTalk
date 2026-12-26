---
name: queryIsAtStart
type: function
layer: standard library
status: built
synonyms: revQueryIsAtStart
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# queryIsAtStart

Whether a cursor is on the first record.

## Syntax

```syntax
queryIsAtStart(<cursor>)
```

## Description

`True` or `False`.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put queryIsAtStart(tPets)
```

```output
True
```

## Related

[`queryIsAtEnd`](queryIsAtEnd.function.md), [`moveToFirstRecord`](moveToFirstRecord.command.md)
