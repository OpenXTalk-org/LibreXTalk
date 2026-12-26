---
name: queryIsAtEnd
type: function
layer: standard library
status: built
synonyms: revQueryIsAtEnd
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# queryIsAtEnd

Whether a cursor has gone through all the records.

## Syntax

```syntax
queryIsAtEnd(<cursor>)
```

## Description

`True` once `moveToNextRecord` finds no more, not yet on the last record, so `repeat until queryIsAtEnd(...)` sees every record. Also after `moveToLastRecord`, and when the query found nothing.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
put queryIsAtEnd(tPets)
moveToNextRecord tPets
put queryIsAtEnd(tPets)
moveToNextRecord tPets
put queryIsAtEnd(tPets)
```

```output
False
False
True
```

## Related

[`moveToNextRecord`](moveToNextRecord.command.md), [`queryIsAtStart`](queryIsAtStart.function.md)
