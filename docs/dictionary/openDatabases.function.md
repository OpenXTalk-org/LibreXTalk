---
name: openDatabases
type: function
layer: standard library
status: built
synonyms: revOpenDatabases
rules: DB-1
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# openDatabases

The numbers of the open databases, with commas between.

## Syntax

```syntax
openDatabases()
```

## Description

Empty when none is open.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put openDatabases() is tDB
```

```output
true
```

## Related

[`openDatabase`](openDatabase.function.md), [`databaseCursors`](databaseCursors.function.md)
