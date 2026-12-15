# Scripted parts: `part ... end part` (design draft)

Status: the syntax, the message path, and part files are decided (section 10). **Step 1 of section 7 is built** (2026-11-29, rules PRT-1 to PRT-6), and so are part files (PRT-7, PRT-8) step 2, the built-in kinds' properties as data (PRT-9), and step 3, those properties defined in `stdlib/parts.xt` (PRT-10; see CLAUDE.md 5.10). Not yet: versions in part files, handlers and roles in the built-in kinds' definitions, and kind names as data. It turns CLAUDE.md 5.10 (Decided: parts come from `part ... end part` definitions, and the standard library defines the standard set) and the sketch in section 11 into a design that can be built in steps. Each section ends with the choice I recommend; the questions for the maintainer are collected at the end.

## 1. What a part definition is

A part definition makes a new **kind** of object, as `button` and `field` are kinds. A script can then `create Counter "c1"`, refer to `Counter "c1"` or `Counter 2`, count `the number of Counters`, and set and get its properties, exactly as with the built-in kinds.

```
part Counter extends group
  -- Properties every Counter has: name, default, and (optionally) a type.
  property count default 0 type integer
  property step default 1 type number
  property label default "Count"

  -- Parts every new Counter starts with.
  contains
    button "minus" at 0,0 size 24,24 with label "-"
    field "display" at 28,0 size 60,24
    button "plus" at 92,0 size 24,24 with label "+"
  end contains

  -- A computed property: read with `the doubled of Counter 1`.
  getProp doubled
    return the count of me * 2
  end doubled

  -- Every set of `count` comes here first.
  setProp count pValue
    if pValue < 0 then throw "count must be 0 or more"
    pass count
  end count

  on mouseUp
    if the short name of the target is "plus" then set the count of me to the count of me + the step of me
    if the short name of the target is "minus" then set the count of me to the count of me - the step of me
    put the count of me into field "display" of me
  end mouseUp
end part
```

Recommendation: this shape, a block at the top level of a script, like `on` and `function`, with `property`, `contains`, and ordinary handlers inside.

## 2. Where definitions live, and who can see them

Three places, one syntax:

| Defined in | Seen by | Saved |
|---|---|---|
| the standard library | every stack | with the engine (it is the engine's) |
| a library loaded with `start using` (later) | every stack while loaded | with that library's stack |
| a stack's own script | that stack and its substacks | with the stack, in its stack file |
| its own file, `.xtpart` (maintainer, 2026-11-29) | whatever loads it | in that file, and copied into each stack that uses it (below) |

A name may not shadow a core kind (`card`, `stack`, `part`): that is a reserved error when the script loads (5.7). A stack's definition may shadow a library one for that stack only, as handlers do.

**Part files, for sharing (Decided, maintainer 2026-11-29).** A `.xtpart` file is plain xTalk text: one or more `part ... end part` definitions, with any handlers they share, and a header comment naming the part and its version. Proposed details:

- **Loading:** `start using file "counter.xtpart"` loads its definitions for every stack (as a library); `stop using file ...` unloads them. Reading a file goes through the host and the permission check of the user levels (CLAUDE.md 5.21), so a stack can't load part files where files are not allowed.
- **Stacks stay whole:** when a stack that has instances of a file's kind is saved, the definition's source is copied into the stack file (with the file's name and version), so the stack still opens where the file is not. Loading a newer version of the file replaces the copy for the session, and a warning says so; the stack keeps the copy it was saved with until it is saved again.
- **One format, one language:** a part file is ordinary xTalk text, readable and diffable, never a compiled binary; a bytecode cache beside it is optional and always rebuilt from the source (5.11).
- **Sharing more:** later, an extension package (CLAUDE.md section 11) can bundle part files with images and other resources.

Recommendation: definitions are compiled when their script is set or loaded, like handlers; a kind registry (by name, with its plural) replaces the hard-coded `ObjKind` list step by step (section 7).

## 3. Messages: a part's handlers come right after the object's own

A part instance can still have its own script (`set the script of Counter 1 to ...`). The message path becomes:

```
the instance's own script
  -> its part definition's handlers
  -> the definitions it extends, nearest first
  -> its owner (group, card, background, stack) as today
  -> loaded handlers, the standard library, the built-ins
```

So an instance can override or `pass` to its definition, and a definition can `pass` to the kind it extends. This is what LiveCode calls a *behavior*, attached by kind instead of by property. `me` in a definition's handler is the instance; `the target` is unchanged.

Recommendation: this path. It gives inheritance without a second mechanism.

## 4. Properties

- `property <name> default <value> [type <type>] [read-only]`. Types: `text` (the default), `number`, `integer`, `boolean`, `color`, `rect`, `point`, `array`, `data` (binary). A value of the wrong type is an error when set, as built-in properties are checked today.
- Declared properties are **built-in properties of that kind**: they are saved only when they differ from the default, they appear in `the properties of`, and they never go to a *custom*-property `getProp` (but the definition's own `getProp`/`setProp` for a declared property work as observers, as above).
- A definition inherits the properties of the kind it extends (`extends group` brings `rect`, `visible`, the colors, and so on).

Recommendation: declared, typed properties; `setProp` in the definition is the observer mechanism (no separate `on change` syntax).

## 5. Composition: `contains`

`contains ... end contains` lists the parts every new instance starts with: kind, name, place (`at x,y size w,h`, relative to the instance), and properties (`with label "-"`). They are created as children when the instance is created, and saved like any children, so a later change to the definition does not change existing instances' children (a stack keeps what it has; open question 5).

Inside a definition, `field "display" of me` reaches a child.

Recommendation: create-time composition only, at first; live re-composition when a definition changes is a later question.

## 6. Drawing: presentation roles

A definition can name its presentation role (`role pushButton`, `role container`, `role textField`, ...). If it doesn't, it takes its base kind's role (`extends group` draws as a container with its children). A backend that has a native widget for the role uses it; otherwise the drawn fallback (R2). A definition never contains drawing code: what it looks like comes from its role, its properties (colors, rect), and its children.

Recommendation: roles only, as above; a scripted drawing API (a canvas part) is a separate, later design.

## 7. The standard kinds become definitions

The end state (R14): `stdlib/parts.xt` defines `button`, `field`, `scrollbar`, `image`, `graphic`, `group`, `player`, `browser`, and the rest with `part ... end part`, and `objects.rs` keeps only the generic machinery (the arena, properties, children, scripts, the message path, roles). Getting there safely:

1. **Registry and user parts.** Add the kind registry beside the hard-coded kinds; let scripts define new kinds that `extend` a built-in one. Built-in kinds stay as they are.
2. **Properties as data.** Move each built-in kind's property table (`objects.rs` prototypes) into the registry, unchanged in behavior; the dictionary's coverage test keeps every property documented.
3. **Standard kinds in xTalk.** Define the standard kinds in `stdlib/parts.xt` from the registry's data, one kind at a time, with the whole test suite as the check that nothing changed.

Recommendation: step 1 first, as its own pull request; steps 2 and 3 after the maintainer has used step 1.

## 8. Stack files and interchange

- An instance is saved as `<xt-part kind="Counter" ...>` (or `<xt-counter>` for a short custom element name; open question 6) with its non-default properties and children.
- A stack's own definitions are saved in the stack's script, as today.
- Opening a stack whose instances use a kind no loaded definition provides: the instances open as plain `part`s with their properties and children kept, and a warning names the missing kind (never silently dropped; 5.12).
- OXT and LiveCode widgets map to definitions where one exists (`com.livecode.widget.browser` to `browser`), else to such a placeholder.

## 8a. Planned additions (maintainer's research notes, 2026-12-15)

Kept from notes on how other systems did custom parts (Oracle Media Objects, LiveCode widgets, Director), where they fit:

- **A stable kind identifier beside the script name.** Today a kind is known by its name (`dataSheet`), so two libraries that both define `chart` clash, and a saved stack can't say which it meant. Proposed: each kind has a reverse-DNS identifier (`org.librextalk.button`, `com.acme.chart`), saved with each instance; scripts keep the short nouns (`chart 1`, `the number of charts`); LiveCode's widget kinds already look like this (`com.livecode.widget.clock`), and Oracle Media Objects, by the notes, saved a type code with each part for the same reason. To decide before the stack file format settles.
- **A fallback chain** when a kind isn't available: a backend's own drawing of it, then an xTalk version of it, then the placeholder of section 8; its data is kept and saved back unchanged.
- **`part id 5` always works**, whatever the kind, so scripts don't break when a library is missing.
- **One driver interface for parts** (create, load, save, get and set properties, events, paint), whoever implements it: xTalk definitions now, web components, later compiled parts.
- **The later drawing design (section 6) as a list of drawing commands** (paths, fills, strokes, text, images, transforms, save and restore) that each backend plays back: a `<canvas>` on the web, Rust natively. It would serve scripted parts and, later, LCB widgets, whose canvas library maps onto it; check first what the engine's SVG support already gives.
- **LiveCode Builder bytecode (`.lcm`) later** (maintainer, 2026-12-15), clean-room by observation only: compile tiny `.lcb` fixtures with `lc-compile` and work the format out from the bytes, in separate crates. Claimed details of its VM found in AI answers (opcode names, a register machine) are not to be relied on.
- Compiled parts as WebAssembly modules would need a WebAssembly runtime in the native app; not unless xTalk parts prove too slow.

## 9. What this does not include

- No second language: definitions are xTalk (5.11).
- No drawing code in definitions (section 6).
- No multiple inheritance or mixins at first; one `extends`.

## 10. Questions for the maintainer

1. ~~**Syntax.**~~ **Decided (maintainer, 2026-11-29): declarations,** as in section 1: `property <name> default <value> [type <type>]` on its own line, and child parts in `contains ... end contains` with `at x,y size w,h` and `with <property> <value>`.
2. ~~**Message path.**~~ **Decided (maintainer, 2026-11-29): own, part, owners,** as in section 3: the instance's own script, then its part definition, then the definitions it extends, then its owners (card, background, stack), then libraries, the standard library, and the built-ins. One instance can override its part; the part comes before the card (as LiveCode's behaviors).
3. ~~**Where definitions live.**~~ **Answered (2026-11-29): also in their own files, for sharing.** Section 2 proposes `.xtpart` files of plain xTalk, loaded with `start using file ...` through the host's permission check, and copied into the stacks that use them so a stack stays whole. Do those details suit you?
4. **Plurals.** Automatic (`Counter` to `Counters`), or declared (`part Mouse plural Mice`)? I suggest automatic, with an optional `plural` to override. *Built that way, Provisional.*
5. **Changing a definition.** When a stack's definition changes, existing instances keep their children and get any new properties at their defaults. Is that the right default? *Built that way, Provisional.*
6. **In stack files**, `<xt-part kind="Counter">` (one element for all scripted kinds) or `<xt-counter>` (one per kind)? *Built as a third option, Provisional:* the base kind's element with an attribute, `<xt-group xt-part="Counter">`, so a reader without the definition still has an ordinary group with everything in it.
