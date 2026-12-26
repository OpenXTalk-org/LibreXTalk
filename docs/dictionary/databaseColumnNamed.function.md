---
name: databaseColumnNamed
type: function
layer: standard library
status: built
synonyms: revDatabaseColumnNamed
rules: DB-4, DB-5
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseColumnNamed

A column's value in the current record, by the column's name.

## Syntax

```syntax
databaseColumnNamed(<cursor>, <name>)
```

## Description

Upper and lower case don't count. No such column gives a text that begins with `revdberr`. Text outside ASCII comes back as UTF-8 data, as from `dataFromQuery`.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put databaseColumnNamed(tPets, "age")
```

```output
4
```

## Related

[`databaseColumnNumbered`](databaseColumnNumbered.function.md), [`queryDatabase`](queryDatabase.function.md)
