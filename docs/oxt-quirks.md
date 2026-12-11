# OpenXTalk quirks libreXTalk follows

Behaviors of OpenXTalk (OXT) that are surprising, but that libreXTalk copies so scripts written for OXT run unchanged (maintainer, 2026-12-11). Each one gives:
- what OXT does, with the version and date observed;
- what a cleaner rule would have been;
- where libreXTalk implements it.

Deliberate **differences** are listed at the end.

Observed in OXT-Beyond 9.7.1 unless noted. Problems in OXT's dictionary itself are in `docs/oxt-dictionary-notes.md`.

## Kinds of values (`is strictly`, TYP-3)

Observed 2026-12-11.

- **Numbers written in a script are strings.** `5 is strictly an integer` is false, and so is `"5"`. Only a value made by arithmetic or a count has a number kind.
- **All arithmetic is real, even with whole numbers.** `2 + 3`, `6 / 2`, `7 div 2`, `7 mod 2` and `-5` are strictly reals, never integers. A cleaner rule would make whole results integers.
- **Rounding gives reals.** `trunc(5.5)`, `round(5.5)` and `random(5)` are strictly reals, though they are always whole.
- **Time is real.** `the ticks`, `the seconds` and `the milliseconds` are strictly reals.
- **Counts and positions are the only integers:** `the length`, `the number of …`, `offset`, `lineOffset`, `charToNum`, `byteToNum` and `the paramCount`.
- **`empty` is a string, not nothing.** Only a variable that was never set, or a handler that returned no value, is strictly nothing. So `put empty into x` makes `x` a string.
- **A missing array element is a string,** not nothing.
- **`-2147483647 as an integer` is a real.** `as` binds tighter than the minus sign, so this negates an integer, and negation is arithmetic.

## Conversions (`as`, TYP-4)

Observed 2026-12-11.

- **`1 + 2 as a string` converts only the 2,** so the result is still a real. That matches OXT's dictionary, but it surprises anyone reading it as `(1 + 2) as a string`.
- **`empty as a number` is 0,** while `empty as a boolean` is an error.

## Existence (OBJ-45)

Observed 2026-12-11.

- **A chunk of a variable never exists.** `exists(line 1 of tVar)` is false even when the line is there, and so is `there is a line 1 of tVar`.
- **A chunk of a field stands for the field.** `exists(line 1 of field 1)` is true even for an empty field.

## Differences: where libreXTalk does not follow OXT

- **`"inf"` is not a number** (VAL-16). OXT counts it as one, which lets infinity into arithmetic through `is a number` checks.
