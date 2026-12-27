---
name: openDatabase
type: function
layer: standard library
status: built
synonyms: revOpenDatabase
rules: DB-1, FGN-1, FGN-2
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# openDatabase

Opens an SQLite database file, and gives its number.

## Syntax

```syntax
openDatabase("sqlite", <file> [, <options>])
```

## Description

The other database functions and commands take this number. A file that isn't there is made. `:memory:` in place of a file is a database that is gone when it is closed.

If it can't be opened you get a message instead of a number, so check with `is an integer`. The option `uri` lets the file be a `file:` address, such as `file:pets.db?mode=ro` to only read it. Extensions to SQLite can't be loaded.

It needs user level 6, as any use of files does. In a web page SQLite is loaded when the first database is opened (about half a megabyte), and a database is one of the page's files: it lasts as long as the page, or, in the folders `specialFolderPath("support")` and `specialFolderPath("preferences")`, in the browser, which keeps about 5 MB for all of a site's files. A database picked on the person's disk is opened as a copy. Only SQLite is built in, not the servers OpenXTalk can reach (MySQL, PostgreSQL, ODBC, Oracle).

## Examples

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
if tDB is not an integer then answer tDB
put databaseType(tDB)
closeDatabase tDB
```

```output
SQLITE
```

## Related

[`executeSQL`](executeSQL.command.md), [`dataFromQuery`](dataFromQuery.function.md), [`queryDatabase`](queryDatabase.function.md), [`closeDatabase`](closeDatabase.command.md)
