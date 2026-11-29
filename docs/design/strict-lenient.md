# Strict and lenient modes, and reserved words (design draft)

Status: **proposal for review** (2026-11-29). Nothing here is built. It turns CLAUDE.md 5.7 (strict and lenient modes, Open) and 5.8 (reserved words, direction decided, word list open) into a design that can be built in small steps. Each section ends with the choice I recommend; the questions for the maintainer are collected at the end, to be asked one or two at a time.

## 1. Why

Two pulls in different directions, both goals of the project:

- **Compatibility and beginners.** HyperCard avoided errors wherever it could: an unassigned variable is its own name (`put banana` shows `banana`), an out-of-range chunk is empty. Old stacks rely on this, and a beginner meets fewer walls (CLAUDE.md 5.21).
- **Catching mistakes.** A misspelled variable that silently becomes text, or a chunk that silently reads empty, hides bugs. The maintainer's own change (commit `4835f21`, an out-of-range chunk is an error) is a vote for this.

Two modes let each stack choose, without forking the language: same syntax, same library, only the behaviors in section 3 differ.

## 2. How it behaves today (measured 2026-11-29, `xt run`)

| Case | Today | Which mode that is |
|---|---|---|
| reading an unassigned variable (`put banana`) | its own name, `banana` | lenient |
| reading an out-of-range chunk (`word 5 of "a b"`) | error | strict |
| reading an unset custom property | empty | (both, see 3) |
| arithmetic on empty (`empty + 1`) | error | strict (HyperCard and LiveCode give 1) |
| arithmetic on other text (`"abc" + 1`) | error | both |
| `if "yes" then` | error, "Expected true or false" | both |
| deleting a chunk that isn't there (`delete word 7 of y`) | nothing happens | lenient |
| putting into a word beyond the end | error | strict |
| putting into an item or line beyond the end | pads with delimiters | both (HyperCard does this) |
| a handler named after a statement (`on put`, `on if`) | **accepted, and can never run** | a gap: neither |
| a handler named after a built-in function (`function length`) | overrides it | both (overridable, 5.3) |
| a handler named after a library name (`function systemVersion`) | overrides it | both, unless protected |
| a variable named after a chunk word (`put 2 into word`) | works, read from context | lenient |
| sending a message nobody handles (`send "nosuch"`) | error | both |

So the engine is already a mix. The design gives the mix a name and a switch.

## 3. What changes with the mode

One `Mode` value, read by the VM and the loader, with every mode-dependent behavior behind it (5.7's suggestion), so changing a rule later touches one place.

| Rule | Behavior | Lenient | Strict |
|---|---|---|---|
| MOD-1 | reading an unassigned variable | its own name | error: "x has no value (did you mean \"x\"?)" |
| MOD-2 | reading an out-of-range chunk | empty | error (today's behavior) |
| MOD-3 | empty in arithmetic | 0, as HyperCard and LiveCode | error (today's behavior) |
| MOD-4 | deleting a chunk that isn't there | nothing | error |
| MOD-5 | putting into a word or character beyond the end | pads with spaces (to check against HyperCard) | error (today's behavior) |
| MOD-6 | chunk words and object kinds as variable names (`word`, `line`, `button`) | allowed, read from context | reserved (error when the script loads) |

The same in both modes (not mode-dependent):

- An unset custom property reads empty. Scripts probe properties often; an error would break common code for little gain.
- Text that isn't a number in arithmetic, a condition that isn't true or false, dividing by zero, and an unhandled message are errors in both.
- Reserved words (section 5) and protected library names are errors in both, reported when the script loads.

Recommendation: these six rules to start, each with its own test in both modes. More can join the table later (for example comparisons of numbers written differently, `1 is "1.0"`, which is true in both today).

## 4. Where the mode is set

| Option | For | Against |
|---|---|---|
| Engine-wide (one setting) | simplest | a strict IDE can't open a lenient HyperCard stack without changing it |
| **Per stack: `the scriptMode of stack`, saved in the stack file** | each stack keeps its own rules wherever it goes; an imported HyperCard stack is simply lenient | a library stack and the stack using it may differ (each runs in its own mode, which is the right thing) |
| Per script (a first line such as `-- mode strict`) | finest grain | many scripts, many places to look; mixed modes inside one stack are confusing |

Recommendation: **per stack**, `the scriptMode of stack` (`strict` or `lenient`), saved with it. A handler runs in the mode of the stack its script belongs to; a standard-library handler runs strict (it is engine code); loose code at the `xt` prompt and in the page's editor runs in the host's default, which `xt --mode lenient` or a page setting can change. Imported stacks from older xTalks (HyperCard, and stacks with no mode saved) open lenient.

## 5. Reserved words

5.8 decided on a small to medium core set, in the Smalltalk tradition. Two kinds of reservation, because they protect against different mistakes:

- **Not a handler name** (both modes): a handler that could never be called, because the parser always reads the word as syntax. Today `on put ... end put` loads without a word and is dead code. Proposed list: the statement words (`put`, `get`, `set`, `add`, `subtract`, `multiply`, `divide`, `delete`, `go`, `send`, `pass`, `return`, `exit`, `next`, `global`, `local`, `if`, `else`, `repeat`, `switch`, `case`, `break`, `try`, `catch`, `throw`, `do`, `answer`, `ask`, `create`, `show`, `hide`, `wait`, `start`, `stop`, ...) and the handler words (`on`, `function`, `getProp`, `setProp`, `end`, `part`). The list is generated from the parser's own statement table, so it can't drift.
- **Not a variable name** (both modes): words that are always syntax wherever they stand: `me`, `the`, `if`, `then`, `else`, `end`, `on`, `function`, `repeat`, `and`, `or`, `not`, `is`, `contains`, `div`, `mod`, and the constants (already enforced). `it` stays a variable.
- **Strict adds** (MOD-6): chunk words and object kinds as variable names (`word`, `line`, `item`, `char`, `button`, `card`, ...), so `put word into line` is no longer legal in strict mode, while lenient keeps reading it from context.

Commands such as `add`, `answer`, or `go` leave the list if and when syntax declarations (5.9) move them into the standard library: then they become library names, protected or not, rather than core words.

**Reserved errors** are reported when the script loads (`set the script`, `load`, opening a stack), with the line and a hint: "put is a word of the language, so a handler can't be named put. Rename the handler, for example putValue."

Recommendation: both lists as above, built from the parser's tables; the strict additions in MOD-6.

## 6. Protected library names

Three tiers (5.7): **core** (section 5, fixed), **protected library names** (declared by a library module: a script may not define a handler with that name), and **ordinary library names** (overridable). Proposed: a module marks a handler protected with a comment line the loader reads, `-- protected`, right above it; to start, nothing is protected, so behavior is unchanged until a module opts in. Defining a protected name is a reserved error in both modes.

## 7. User levels and modes

5.21 suggested lenient at low levels. Proposed: the mode belongs to the stack, not the level, so a stack behaves the same for everyone; but **error messages at levels 1 to 5 add a hint**, and a new stack made at levels below 5 starts lenient. (The level never changes how a stack runs, only how friendly the messages are and what a new stack starts with.)

## 8. Building it, in steps

1. `Mode` and `the scriptMode of stack` (saved; imported stacks lenient), the host default, and MOD-1 to MOD-5 behind it, each with a test in both modes.
2. Reserved handler names and reserved variable names (both modes), generated from the parser's tables, reported at load time.
3. MOD-6, the strict-only reserved words.
4. Protected library names.

Each step is its own pull request, and the dictionary gets a `scriptMode` entry.

## 9. Questions for the maintainer

1. **Two modes, per stack?** Recommended: yes, `the scriptMode of stack`, strict or lenient, saved with the stack; loose code uses the program's default.
2. **The default for a new stack** (and for `xt` and the page): strict or lenient? I lean to **strict** for new stacks, because it matches your out-of-range change and catches mistakes early, with imported old stacks opening lenient. The case for lenient: beginners and HyperCard habits (`put hello`).
3. **The behavior table** (section 3, MOD-1 to MOD-6): anything to add or move?
4. **Reserved words** (section 5): the two lists, and whether strict should also reserve chunk and kind words as variable names.
5. **Protected names** (section 6): a `-- protected` marker in library modules, nothing protected at first?
