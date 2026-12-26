---
name: currentRecord
type: function
layer: standard library
status: built
synonyms: revCurrentRecord
rules: DB-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# currentRecord

Which record a cursor is on, counting from 0.

## Syntax

```syntax
currentRecord(<cursor>)
```

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put queryDatabase(tDB, "select * from pets") into tPets
moveToNextRecord tPets
put currentRecord(tPets)
```

```output
1
```

## Related

[`moveToNextRecord`](moveToNextRecord.command.md), [`numberOfRecords`](numberOfRecords.function.md)
