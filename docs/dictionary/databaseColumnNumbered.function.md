---
name: databaseColumnNumbered
type: function
layer: standard library
status: built
synonyms: revDatabaseColumnNumbered
rules: DB-4, DB-5
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseColumnNumbered

A column's value in the current record, by the column's number.

## Syntax

```syntax
databaseColumnNumbered(<cursor>, <number>)
```

## Description

The first is 1. No such column gives a text that begins with `revdberr`.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put databaseColumnNumbered(tPets, 1)
```

```output
Rex
```

## Related

[`databaseColumnNamed`](databaseColumnNamed.function.md), [`databaseColumnIsNull`](databaseColumnIsNull.function.md)
