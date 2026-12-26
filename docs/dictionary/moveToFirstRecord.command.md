---
name: moveToFirstRecord
type: command
layer: standard library
status: built
synonyms: revMoveToFirstRecord
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# moveToFirstRecord

Moves a cursor to the first record.

## Syntax

```syntax
moveToFirstRecord <cursor>
```

## Description

`the result` is `True`, or `False` when there is no such record.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
moveToLastRecord tPets
moveToFirstRecord tPets
put databaseColumnNamed(tPets, "name")
```

```output
Rex
```

## Related

[`moveToNextRecord`](moveToNextRecord.command.md), [`moveToPreviousRecord`](moveToPreviousRecord.command.md), [`queryIsAtEnd`](queryIsAtEnd.function.md)
