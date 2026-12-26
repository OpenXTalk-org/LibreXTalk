---
name: commitDatabase
type: command
layer: standard library
status: built
synonyms: revCommitDatabase
rules: DB-2
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# commitDatabase

Keeps the changes made since `begin transaction`.

## Syntax

```syntax
commitDatabase <database>
```

## Description

With no transaction there is nothing to do.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
executeSQL tDB, "begin transaction"
executeSQL tDB, "delete from pets where age > 5"
commitDatabase tDB
put dataFromQuery(,, tDB, "select count(*) from pets")
```

```output
1
```

## Related

[`rollBackDatabase`](rollBackDatabase.command.md), [`executeSQL`](executeSQL.command.md)
