---
name: insert script
type: command
layer: engine
status: built
synonyms:
rules: LIB-8
compat: LiveCode
platforms: all
---

# insert script

Puts an object's script at the front or the back of the message path.

## Syntax

```syntax
insert the script of <object> into front
insert the script of <object> into back
```

## Description

A front script gets each message before the object it was sent to, and a back script after every object and library. Use `pass` to let the message go on. The script inserted last comes first. Inserting it again moves it there.

## Examples

```xtalk
create button "B"
set the script of button "B" to "on hello; put 1; end hello"
insert the script of button "B" into back
hello
```

```output
1
```

## Related

[`remove script`](remove-script.command.md), [`frontScripts`](frontScripts.function.md), [`backScripts`](backScripts.function.md), [`start using`](start-using.command.md)
