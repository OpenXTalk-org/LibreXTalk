---
name: databaseType
type: function
layer: standard library
status: built
synonyms: revDatabaseType
rules: DB-1
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# databaseType

What kind of database one is.

## Syntax

```syntax
databaseType(<database>)
```

## Description

Always `SQLITE`, the only kind built in.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put databaseType(tDB)
```

```output
SQLITE
```

## Related

[`openDatabase`](openDatabase.function.md)
