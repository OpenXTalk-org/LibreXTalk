---
name: randomSeed
type: property
layer: object model
status: built
synonyms:
rules: RND-3
compat: LiveCode, OpenXTalk
platforms: all
---

# randomSeed

Where the random numbers begin, a whole number.

## Syntax

```syntax
the randomSeed
set the randomSeed to <number>
```

## Description

Setting it to a number makes `random`, `any`, and `sort ... by random` give the same choices each time after it, which helps when testing a game. The numbers themselves aren't those OpenXTalk gives for the same seed. It is set from the clock when libreXTalk starts. `randomBytes` and `uuid` don't use it.

## Examples

```xtalk
set the randomSeed to 7
put random(100) into tFirst
set the randomSeed to 7
put random(100) is tFirst
```

```output
true
```

## Related

[`random.function`](random.function.md)
