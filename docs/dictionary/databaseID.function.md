---
name: databaseID
type: function
layer: standard library
status: built
synonyms: revDatabaseID
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseID

The number of the database a cursor is from.

## Syntax

```syntax
databaseID(<cursor>)
```

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put databaseID(tPets) is tDB
```

```output
true
```

## Related

[`databaseCursors`](databaseCursors.function.md)
