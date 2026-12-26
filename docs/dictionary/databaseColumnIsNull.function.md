---
name: databaseColumnIsNull
type: function
layer: standard library
status: built
synonyms: revDatabaseColumnIsNull
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseColumnIsNull

Whether a column has no value in the current record.

## Syntax

```syntax
databaseColumnIsNull(<cursor>, <number>)
```

## Description

A `NULL` and an empty text both read as empty; this tells them apart. `True` or `False`.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
executeSQL tDB, "insert into pets values (null, 2)"
put queryDatabase(tDB, "select * from pets where age = 2") into tPets
put databaseColumnIsNull(tPets, 1)
```

```output
True
```

## Related

[`databaseColumnNumbered`](databaseColumnNumbered.function.md)
