---
name: start using
type: command
layer: engine, host
status: partial
synonyms: stop using, start, stop
rules: PRT-7, PRT-8, LIB-7
compat: LiveCode (start using stack); part files are new in libreXTalk
platforms: all
---

# start using

Loads a part file (`.xtpart`), whose part definitions every stack can then use; or puts a stack's handlers in the message path as a library. `stop using` undoes either.

## Syntax

```syntax
start using file <path>
stop using file <path>
start using stack <stack>
stop using stack <stack>
```

## Description

A part file is plain xTalk text holding only `part ... end part` definitions (and comments): a way to share kinds of object between stacks. `start using file` reads it through the host, like `url "file:..."`, so the same permission applies: at the default user level any file, under a lowered level only a file the person chose. Loading a file again replaces what it defined; a kind it defines may not clash with one another file or an object's script defines.

`stop using file` removes its kinds (the folder doesn't matter, only the file's name). Instances keep everything, and their kind mark, so they are that kind again when the file is loaded again.

**Stacks stay whole (PRT-8):** when a stack whose parts use a kind from a part file is saved, a copy of the file goes into the stack file (`<xt-partfile name="badge.xtpart">`), and opening the stack where the file isn't loaded uses that copy. If the file is loaded already, it wins; when the stack's copy differs, `the result` says so after `open stack`.

**Libraries (LIB-7):** `start using stack "Lib"` puts that stack's handlers in every message's path, after the objects and before the standard library, most recently added first, with `me` the library stack; the stack gets `libraryStack`, and `releaseStack` when `stop using stack` takes it out, as in LiveCode. `the stacksInUse` lists them.

Not yet: versions in part files.

## Examples

```xtalk
try
  start using file "nowhere.xtpart"
catch e
  put "no part file here"
end try
```

```output
no part file here
```

```xtalk norun
start using file "parts/counter.xtpart"
create Counter "score"
save this stack as "game.xtstack.html"   -- carries a copy of counter.xtpart
```

## Related

[`part`](part.control.md), [`url`](url.keyword.md)
