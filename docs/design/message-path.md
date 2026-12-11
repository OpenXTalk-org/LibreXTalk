# The message path

What a message meets, in order, from where it is sent to the engine's own
words. This is the reference for every rule that sends, passes, or checks
for a message. Keep it in step with the code: `find_handler_named` and
`loose_or_library` in `crates/xt-core/src/interp.rs`, and `World::path` in
`crates/xt-core/src/objects.rs`.

Started 2026-12-11, at the maintainer's request: the order will grow more
complicated as foreign code (an FFI) is added, so it gets one place.

## 1. The order

A message sent to an object (the target) looks for a handler in these
places, in this order. The first public handler with its name takes it.

1. **Front scripts** (LIB-8): scripts put in front with
   `insert script of x into front`, the latest first. `me` is the object
   whose script it is.
2. **The objects** (`World::path`), from the target outwards:
   1. the target itself;
   2. the groups it is in, innermost first;
   3. the card;
   4. the card's backgrounds, front to back;
   5. the stack;
   6. the stack's main stack, if it is a substack.

   A shared group (one owned by the stack, shown on many cards) leads to
   the card it is shown on, then on as above (OBJ-33). Clips go to their
   stack.

   At each object there are several stops (PRT-5):
   - its own script;
   - then its part definition (`part ... end part`, from
     `stdlib/parts.xt` or a stack's own);
   - then the definitions that one extends, in turn.

   `me` is the object for all of them.
3. **Libraries** (LIB-7): stacks in use (`start using`), the latest first.
4. **Back scripts** (LIB-8): `insert script of x into back`, the latest
   first.
5. **The loose script**: handlers loaded with the running source, such as
   the prompt's or the Message Box's own.
6. **The standard library** (`stdlib/*.xt`, trusted): libraryXTalk's own
   handlers in xTalk. Scripts can override them but never edit them
   (decided).

When none of these has a handler, a message whose name is a LiveCode
synonym tries again under libreXTalk's name (LCN-1, `compat_name`). For
example, a script's `revFoo` handler is found for our `foo`.

Then, for a function call or command with no handler anywhere:

7. **Native functions** (LIB-6): functions Rust modules registered with
   `Interpreter::register_native` (for example `xt-compress`, `xt-image`).
8. **The engine's built-ins**: the JSON and binary functions, `value`, and
   the rest of the engine's own words.
9. **Nothing**: a system message (one the engine or backend sends) is
   dropped quietly; any other is the error "Can't understand".

A handler anywhere on the path therefore overrides a native or built-in
function called by name.

## 2. What doesn't take part

- **Private handlers** (HND-19) are skipped on the path. Only their own
  script can call them.
- **Messages locked** (`lock messages`, the `lockMessages`): the engine
  sends no system messages. Explicit `send`, `dispatch`, and `call` still
  run.
- **Edit mode** (EDM-1): with the pointer tool, the person's mouse and key
  events are held back from scripts and edit the card instead.
- **Built-in properties** (PRT-13): a `getProp` or `setProp` handler for a
  built-in property passes only to the part definitions an instance's kind
  extends, never to its owners' scripts.

## 3. Sending, and what each form tells you

| Form | Path from | `me` | `the target` | No handler | Reports |
|---|---|---|---|---|---|
| event from the backend | the part | the handler's object | the part | dropped | `eventPassed` to the backend (EVT-1) |
| `send m to x` | x | the handler's object | x | error, except system messages | nothing |
| `send m to x in t` (TMR-1) | x, later | as `send` | x | dropped | the id in `the result` |
| `dispatch m to x` (DSP-1, DSP-2) | x | as `send` | x | no error | `it`: `handled`, `unhandled`, or `passed` |
| `call m of x` (CAL-1) | x | x's handler's object | **the caller's** | error | the handler's value in `the result` |
| a plain call, `foo` | the caller's `me` | as above | the caller's target | error | its value or `the result` |

`send` and `dispatch` make the target's stack the default stack while the
handler runs; `call` leaves the default stack as it was.

### `pass`

`pass m` ends the handler and goes on from the stop after it, along the
same path. It remembers which zone the handler was found in (front,
objects, libraries, back), because one object can be on the path twice.
Passed off the end:
- a key's default action happens (EVT-1);
- a `dispatch`ed message makes `it` `passed` (DSP-2);
- a property handler leaves the engine to get or set the property.

## 4. When messages are sent at all

- **Unheard mouse messages aren't sent** (EVT-12). The page asks
  `Interpreter::heard` before queuing `mouseDown`, `mouseUp`,
  `mouseStillDown`, `mouseEnter`, `mouseLeave`, `mouseRelease`, and the
  double and backdrop ones. `heard` walks this same path, so its answer
  matches what a send would find. Keys, drags, and field messages are
  always sent.
- **Double-clicks** (EVT-9): `mouseDoubleDown` and `mouseDoubleUp` that
  nothing hears arrive as `mouseDown` and `mouseUp`, so a stack with no
  double handlers loses no click.
- **While a script runs**, events wait, unless:
  - it is parked on a modal stack;
  - or it is in `wait ... with messages` (CTL-14). Then events run their
    handlers on top of it, and the wait goes on afterwards.

## 5. Planned: foreign code (an FFI)

Not built. This section records the intended rule, so that adding foreign
functions doesn't reorder anything above.

- **Foreign functions join at step 7, beside the natives.** Every script
  handler on the path still comes first, so a stack can always wrap or
  replace a foreign function with a handler of the same name.
- **Foreign code never gets messages sent along the path.** It is called
  by name, like a native function, and doesn't receive `mouseUp` and
  friends. A foreign library that wants events gets them from a small
  xTalk library stack that `start using` puts at step 3 and that calls it.
- **Names clash in this order:** a handler first, then a native, then a
  foreign function, then a built-in. A foreign function shadowing a
  built-in is a warning when it is loaded.
- **The `heard` check (EVT-12) ignores foreign functions**, as it ignores
  natives: only handlers hear messages.

Open questions for the maintainer:
- Should foreign functions come before natives, so a foreign library can
  replace one of ours?
- Should commands (not only functions) be able to come from foreign code?
