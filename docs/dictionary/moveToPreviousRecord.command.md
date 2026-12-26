---
name: moveToPreviousRecord
type: command
layer: standard library
status: built
synonyms: revMoveToPreviousRecord
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# moveToPreviousRecord

Moves a cursor to the previous record.

## Syntax

```syntax
moveToPreviousRecord <cursor>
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
moveToPreviousRecord tPets
put databaseColumnNamed(tPets, "name")
```

```output
Rex
```

## Related

[`moveToNextRecord`](moveToNextRecord.command.md), [`queryIsAtEnd`](queryIsAtEnd.function.md)
