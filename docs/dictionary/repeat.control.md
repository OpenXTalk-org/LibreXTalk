---
name: repeat
type: control
layer: core syntax, engine
status: built
synonyms:
rules: CTL-8, ARR-7
compat: HyperCard, LiveCode
platforms: all
---

# repeat

Runs statements again and again: forever, a number of times, while or until a condition holds, with a counter, or for each piece of text or array.

## Syntax

```syntax
repeat [forever]
repeat <n> [times]
repeat while | until <condition>
repeat with <var> = <start> to | down to <end>
repeat for each key | element <var> in <array>
repeat for each line | word | item | char <var> in <text>
  <statements>
end repeat
```

## Description

`exit repeat` leaves the loop; `next repeat` starts the next turn. `repeat for each` takes its pieces once, when the loop starts.

## Examples

```xtalk
repeat with i = 1 to 3
  put i
end repeat
repeat for each word w in "red green"
  put w
end repeat
```

```output
1
2
3
red
green
```

## Related

[`exit`](exit.command.md), [`next repeat`](next-repeat.control.md)
