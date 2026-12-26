---
name: dataFromQuery
type: function
layer: standard library
status: built
synonyms: revDataFromQuery
rules: DB-3, DB-5, FGN-3
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# dataFromQuery

The records a query finds, as text.

## Syntax

```syntax
dataFromQuery([<columnDelimiter>], [<rowDelimiter>], <database>, <sql> [, <variableNames>])
```

## Description

A tab goes between columns and a return between records, unless you give others.

`:1`, `:2` and so on in the SQL stand for values, which come from the variables whose *names* follow, in quotes: this is the safe way to put what a person typed into SQL. A name may be an element, `"tPet[age]"`, or one array whose elements 1, 2, and so on are the values. Put `*b` before a name to store its value as binary data.

If something is wrong, the text begins with `revdberr`. Text outside ASCII comes back as UTF-8 data, as in OpenXTalk: use `textDecode(it, "UTF-8")`.

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
executeSQL tDB, "insert into pets values ('Rex', 4), ('Tom', 9)"
put 5 into tAge
put dataFromQuery(comma, return, tDB, "select * from pets where age > :1", "tAge")
```

```output
Tom,9
```

## Related

[`queryDatabase`](queryDatabase.function.md), [`executeSQL`](executeSQL.command.md)
