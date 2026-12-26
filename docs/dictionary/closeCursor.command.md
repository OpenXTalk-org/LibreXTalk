---
name: closeCursor
type: command
layer: standard library
status: built
synonyms: revCloseCursor
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# closeCursor

Closes a cursor.

## Syntax

```syntax
closeCursor <cursor>
```

## Description

Its records leave memory. Closing the database closes its cursors too.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
closeCursor tPets
put databaseCursors(tDB) is empty
```

```output
true
```

## Related

[`queryDatabase`](queryDatabase.function.md), [`closeDatabase`](closeDatabase.command.md)
