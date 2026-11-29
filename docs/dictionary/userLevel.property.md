---
name: userLevel
type: property
layer: engine, host, backend
status: partial
synonyms:
rules: ULV-1 to ULV-4
compat: HyperCard
platforms: all
---

# userLevel

How much the person using the stack may do, and which powers its scripts may use: 1 to 6.

## Syntax

```syntax
the userLevel
set the userLevel to <1 to 6>
```

## Description

| level | name | what it allows today |
|---|---|---|
| 1 | Browsing | clicking, going between cards; no typing into fields |
| 2 | Typing | also typing into fields |
| 3 | Painting | (painting tools, when they exist) |
| 4 | Authoring | (editing tools, when they exist) |
| 5 | Scripting | (the script editor, when the IDE exists) |
| 6 | Advanced | shell commands; later JavaScript, files without a dialog, and foreign code |

Levels 1 to 5 are HyperCard's, and as there they limit what the *person* can do; a stack's scripts can still change the stack at any level. Level 6 is for powers HyperCard never had, which can reach outside the stack.

By default nothing is restricted: the level starts at 6. It is meant to be set on purpose, for example by an educator in a classroom: `xt --max-user-level 2`, or a web page opened as `librextalk.html?maxUserLevel=2`, sets the highest level allowed. A script may lower the level and raise it again, never above that ceiling, so a stack can't undo the limit. A program's own permissions stay separate: shell commands still need `xt --allow-shell`, and a browser has no shells. A refusal says what was needed and why. The name of level 6 is Provisional.

## Examples

```xtalk
set the userLevel to 2
put the userLevel
```

```output
2
```

## Related

[`shell`](shell.function.md), [`do`](do.command.md)
