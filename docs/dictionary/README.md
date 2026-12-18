# The libreXTalk dictionary

One file per entry: every command, function, property, message, keyword, control structure, operator, constant, chunk, and object kind the engine has. The searchable page is built from these files by `node tools/dictionary.mjs` and published at https://openxtalk-org.github.io/LibreXTalk/dictionary.html.

## Checked on every test run

`cargo test -p xt-core --test dictionary` (in `crates/xt-core/tests/dictionary.rs`):

- **DIC-1:** every entry has the header below, and its file is named `<name>.<type>.md`. Symbols are spelled out in file names (`not-equals.operator.md` for `<>`), and spaces become hyphens (`next-repeat.control.md`).
- **DIC-2:** everything the engine knows has an entry, by its name or a synonym: every built-in function, built-in property, standard-library handler (not its `private` helpers, which their code comments document; maintainer, 2026-12-18), and statement word. New syntax without an entry fails the tests.
- **DIC-3:** every ` ```xtalk ` example runs in a fresh engine, and when an ` ```output ` block follows it, `put` must show exactly those lines. Mark an example ` ```xtalk norun ` when it needs something the test host can't give (a shell, a file, a real platform).
- **DIC-4:** the IDE's own handlers, those broadly useful to people writing the IDE and its add-ons, are in the IDE category: their header has `category: ide`, and the page shows them in an IDE section of their own, after the syntax types, each with its type as a tag. Every handler of the IDE's library modules (`ide`, `msgbox`, `edit`) is in such an entry, unless it handles a standard message with an entry of its own (maintainer, 2026-12-05).

## An entry

````markdown
---
name: send
type: command
layer: object model, engine
status: built
synonyms:
rules: TMR-1, TMR-5
compat: HyperCard, LiveCode
platforms: all
---

# send

One sentence: what it does.

## Syntax

```syntax
send <message> to <object> [in <amount> [seconds | ticks | milliseconds]]
```

## Description

The rules that matter to a scripter.

## Examples

```xtalk
send "greet Ada" to button "B"
```

```output
hello Ada
```

## Related

[`cancel`](cancel.command.md)
````

- **type:** `command`, `function`, `property`, `message`, `control` (control structures and handler forms), `keyword`, `operator`, `constant`, `chunk`, or `object`.
- **layer:** where it is implemented, one or more of `core syntax` (the parser), `engine` (native code in the VM), `object model`, `standard library` (xTalk in `crates/xt-core/src/stdlib/`), `host` (answered by the program embedding the engine), and `backend` (drawn or sent by a toolkit backend, such as the web page).
- **status:** `built`, `partial`, or `planned`.
- **synonyms:** other names that mean the same, comma-separated; the coverage check counts them.
- **helpers:** optional. The standard library's own helper handlers that this entry covers, such as `xtMove` for `move`, comma-separated. The coverage check counts them; they are not synonyms.
- **category:** optional. `ide` for the IDE's own handlers, shown in the IDE section of the page instead of their type's (DIC-4).
- **rules:** the rule IDs in CLAUDE.md and the Dialect Spec.
- **compat:** other xTalks with the same thing, as far as we know (from their documentation; check names against OXT's).

## Clean room

Entries are written fresh from what our engine does. Never copy text from LiveCode's, OXT's, or any other dictionary (CLAUDE.md, section 4).
