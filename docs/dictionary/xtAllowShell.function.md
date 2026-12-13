---
name: xtAllowShell
type: function
layer: standard library
category: ide
status: built
synonyms:
rules: SHL-1, SHL-2, SHL-3
compat:
platforms: macOS, Linux, Windows
---

# xtAllowShell

Tells whether the libreXTalk app lets scripts run shell commands; given true or false, it turns them on or off first. File > Allow Shell Commands uses it.

## Syntax

```syntax
xtAllowShell()
xtAllowShell(<trueOrFalse>)
```

## Description

Shell commands are off until the person turns them on. Turning them on, the app asks in the system's own dialog, which no script can answer, and the choice is kept between launches. A standalone built with `node tools/standalone.mjs --native --allow-shell` starts with them on, without asking.

While they are on, [`shell`](shell.function.md) and `do ... as shell` run their command in the app, with the person's permissions, and the script waits for it. In a browser page it is always false.

## Examples

```xtalk norun
if xtAllowShell() is "true" then put shell("ls")
```

## Related

[`shell`](shell.function.md)
