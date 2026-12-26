---
name: databaseColumnNames
type: function
layer: standard library
status: built
synonyms: revDatabaseColumnNames
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseColumnNames

The names of a query's columns, with commas between.

## Syntax

```syntax
databaseColumnNames(<cursor>)
```

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put databaseColumnNames(tPets)
```

```output
name,age
```

## Related

[`databaseColumnNamed`](databaseColumnNamed.function.md), [`databaseColumnTypes`](databaseColumnTypes.function.md)
