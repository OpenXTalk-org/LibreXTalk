---
name: executeSQL
type: command
layer: standard library
status: built
synonyms: revExecuteSQL
rules: DB-2, DB-3, FGN-3
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# executeSQL

Runs SQL that changes a database.

## Syntax

```syntax
executeSQL <database>, <sql> [, <variableNames>]
```

## Description

`:1`, `:2` and so on in the SQL stand for values, which come from the variables whose *names* follow, in quotes: this is the safe way to put what a person typed into SQL. A name may be an element, `"tPet[age]"`, or one array whose elements 1, 2, and so on are the values. Put `*b` before a name to store its value as binary data.

`the result` is how many records changed, or a message if something is wrong. Several statements may follow each other, with `;` between.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put "Kit" into tName
put 1 into tAge
executeSQL tDB, "insert into pets values (:1, :2)", "tName", "tAge"
put the result
```

```output
1
```

## Related

[`dataFromQuery`](dataFromQuery.function.md), [`queryDatabase`](queryDatabase.function.md), [`commitDatabase`](commitDatabase.command.md)
