---
name: seek
type: command
layer: engine
status: built
synonyms: 
rules: STR-9
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# seek

Moves to a place in an open file, where the next `read` or `write` starts.

## Syntax

```syntax
seek to <number> in file <path>
seek relative <number> in file <path>
seek rel <number> in file <path>
```

## Description

`seek to 100` is after the first 100 bytes, so `seek to 0` is the start; a number below 0 counts back from the end. `seek relative` counts from where the last read, write, or seek ended, forward or, below 0, back. The place never goes before the start or past the end. A file that isn't open is an error.

## Examples

```xtalk
open file "numbers.txt" for update
write "123456789" to file "numbers.txt"
seek to 3 in file "numbers.txt"
read from file "numbers.txt" for 2
put it
close file "numbers.txt"
```

```output
45
```

## Related

[`open`](open.command.md), [`read`](read.command.md), [`write`](write.command.md)
