---
name: numberOfRecords
type: function
layer: standard library
status: built
synonyms: revNumberOfRecords
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# numberOfRecords

How many records a query found.

## Syntax

```syntax
numberOfRecords(<cursor>)
```

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put numberOfRecords(tPets)
```

```output
2
```

## Related

[`queryDatabase`](queryDatabase.function.md), [`currentRecord`](currentRecord.function.md)
