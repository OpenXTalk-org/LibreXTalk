---
name: databaseColumnTypes
type: function
layer: standard library
status: built
synonyms: revDatabaseColumnTypes
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseColumnTypes

What a query's columns hold, with commas between.

## Syntax

```syntax
databaseColumnTypes(<cursor>)
```

## Description

`STRING`, `INTEGER`, `FLOAT`, or `BLOB` (binary data), as in the first record: in SQLite each value has its own type.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put databaseColumnTypes(tPets)
```

```output
STRING,INTEGER
```

## Related

[`databaseColumnNames`](databaseColumnNames.function.md)
