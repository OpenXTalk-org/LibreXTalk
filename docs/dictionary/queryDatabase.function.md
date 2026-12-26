---
name: queryDatabase
type: function
layer: standard library
status: built
synonyms: revQueryDatabase
rules: DB-3, DB-4, FGN-3
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# queryDatabase

Runs a query, and gives the number of a cursor to go through what it found.

## Syntax

```syntax
queryDatabase(<database>, <sql> [, <variableNames>])
```

## Description

A cursor is on one record at a time, at first the first. If something is wrong you get a message instead of a number. `:1`, `:2` and so on in the SQL stand for values, which come from the variables whose *names* follow, in quotes: this is the safe way to put what a person typed into SQL. A name may be an element, `"tPet[age]"`, or one array whose elements 1, 2, and so on are the values. Put `*b` before a name to store its value as binary data.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
repeat until queryIsAtEnd(tPets)
  put databaseColumnNamed(tPets, "name")
  moveToNextRecord tPets
end repeat
closeCursor tPets
```

```output
Rex
Tom
```

## Related

[`moveToNextRecord`](moveToNextRecord.command.md), [`databaseColumnNamed`](databaseColumnNamed.function.md), [`closeCursor`](closeCursor.command.md), [`dataFromQuery`](dataFromQuery.function.md)
