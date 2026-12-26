---
name: closeDatabase
type: command
layer: standard library
status: built
synonyms: revCloseDatabase
rules: DB-1
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# closeDatabase

Closes a database.

## Syntax

```syntax
closeDatabase <database>
```

## Description

Its cursors close too. A number that isn't open is an error.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
closeDatabase tDB
put openDatabases() is empty
```

```output
true
```

## Related

[`openDatabase`](openDatabase.function.md)
