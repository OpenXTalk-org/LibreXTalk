---
name: allowInterrupts
type: property
layer: engine
status: built
synonyms:
rules: INT-1 to INT-3
compat: LiveCode, OpenXTalk
platforms: all
---

# allowInterrupts

Whether the person can stop a running script with a key.

## Syntax

```syntax
the allowInterrupts
set the allowInterrupts to true | false
```

## Description

True at first: Command-period on a Mac, or Control-period or Control-Break elsewhere, stops the running handler and everything that called it, without an error, even inside `try` or `wait`. A dialog on the screen is answered first.

Set it to false around work that mustn't be left half done. The key then does nothing but make [`the interrupt`](interrupt.function.md) true, for a script that wants to end in its own way. It stays as set until a script sets it again; with it false, a script that never ends can't be stopped. A stack's own setting is [`cantAbort`](cantAbort.property.md).

In a web page, a script that runs long without a `wait` lets the browser look for keys about twenty times a second. One that can't be stopped, and hasn't asked for `the interrupt`, runs straight through. In the `xt` command-line program, Control-C ends the program whatever this is.

## Examples

```xtalk
put the allowInterrupts
set the allowInterrupts to false
put the allowInterrupts
```

```output
true
false
```

## Related

[`cantAbort`](cantAbort.property.md), [`interrupt`](interrupt.function.md), [`wait`](wait.command.md)
