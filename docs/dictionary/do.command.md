---
name: do
type: command
layer: engine, host
status: built
synonyms:
rules: DO-1, DO-4, DO-5, JS-1, JS-2
compat: HyperCard, LiveCode
platforms: all
---

# do

Runs xTalk statements as if written in the current handler; or, with `as`, a script in a shell or JavaScript.

## Syntax

```syntax
do <statements>
do <script> as <shell>
do <script> as javascript | js [in <browser part>]
do <script> in <browser part>
```

## Description

`do` without `as` sees and changes the handler's variables, `me`, and parameters; a syntax error is a runtime error `try` can catch, and it can't define handlers. A comma list is one text, the commas kept (`do "rgb(" & r, g, b & ")" as javascript`) (DO-5). With `as shell` (or `sh`, `bash`, `zsh`, `dash`, `ksh`, `fish`, `csh`, `tcsh`, `powershell`, `pwsh`, `cmd`, or `applescript`, which runs through `osascript` on macOS; the name may also be quoted, `as "AppleScript"`, DO-4), the script runs in that shell while only this script pauses; the output goes in `it` and the exit status in `the result`. Shells are denied unless the host allows them.

`as javascript` (or `as js`) runs the code in the page the stack is running in, when it runs in a browser: the value of its last expression goes in `the result` (a promise is waited for first; nothing is empty; an object or array comes back as JSON text), and a JavaScript error is an error `try` can catch. It needs user level 6 (the default) and a program that has JavaScript: the web page does; `xt` doesn't yet and says so. `in <browser part>` runs it inside that browser part's own page. `do tJS in widget "Browser"`, with no `as`, means the same, as LiveCode's browser widget takes it (JS-2).

## Examples

```xtalk
put 2 into x
do "add 3 to x" & return & "put x * 10"
```

```output
50
```

```xtalk norun
do "uname -m" as shell
put it
```

```xtalk norun
do "document.title" as javascript
put "This page is called " & the result
```

## Related

[`value`](value.function.md), [`shell`](shell.function.md)
