---
name: databaseColumnCount
type: function
layer: standard library
status: built
synonyms: revDatabaseColumnCount
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseColumnCount

How many columns a query's records have.

## Syntax

```syntax
databaseColumnCount(<cursor>)
```

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put databaseColumnCount(tPets)
```

```output
2
```

## Related

[`databaseColumnNames`](databaseColumnNames.function.md)
