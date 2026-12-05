---
name: msg
type: keyword
layer: core syntax, host
status: partial
synonyms: message, message box, message window, msg box, msg window
rules: MSG-1, MSG-2, MSG-3
compat: HyperCard, LiveCode
platforms: all
---

# msg

The message box: a container holding the last value shown with `put`.

## Syntax

```syntax
msg
[the] message box | message window | msg box | msg window
the message | the msg
put <value> into | before | after msg
show msg [at <location>]
hide msg
```

## Description

`msg` and its synonyms name the message box (MSG-1). Its contents are the last value `put` showed, with no container or into the message box. Putting into it shows the value, as a `put` with no container does: in the page's message box, the terminal, or the host's console (MSG-2). `before` and `after` add to what it holds.

As HyperCard stacks write it, `put x into message` puts into the message box too. A bare `message` read elsewhere is an ordinary variable, since scripts often name a parameter `message`; write `msg` or `the message` to read the box.

Chunks of the message box (`put x into word 2 of msg`) are not built yet.

Where windows are shown, the message box is a palette stack of its own, "Message Box", which shows the value and has a Command field for typing lines to run; `show msg [at x,y]` and `hide msg` show and hide it (MSG-3, [`showMessageBox`](showMessageBox.message.md)).

## Examples

```xtalk
put "Hello" into msg
put ", world" after the message box
put the number of chars of msg
```

```output
Hello
Hello, world
12
```

## Related

[`put`](put.command.md)
