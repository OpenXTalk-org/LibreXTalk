---
name: databaseCursors
type: function
layer: standard library
status: built
synonyms: revDatabaseCursors
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseCursors

The numbers of a database's open cursors, with commas between.

## Syntax

```syntax
databaseCursors(<database>)
```

## Description

Empty when none is open.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put databaseCursors(tDB) is tPets
```

```output
true
```

## Related

[`queryDatabase`](queryDatabase.function.md), [`databaseID`](databaseID.function.md)
