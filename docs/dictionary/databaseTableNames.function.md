---
name: databaseTableNames
type: function
layer: standard library
status: built
synonyms: revDatabaseTableNames
rules: DB-1
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseTableNames

The names of a database's tables, one a line.

## Syntax

```syntax
databaseTableNames(<database>)
```

## Description

In the order they were made.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put databaseTableNames(tDB)
```

```output
pets
```

## Related

[`executeSQL`](executeSQL.command.md)
