# The debugger (DBG-2 to DBG-17)

Status: **approved by the maintainer, 2026-12-31**, with both proposals under "To decide".

## What it is for

Stop a script at a chosen line, see what its variables hold, and go on a line at a time.
It is for the IDE: in `xt`, in standalones, and in a web page made from a stack, `breakpoint` goes on doing nothing, as OpenXTalk documents, so a stack shipped with one left in still runs.

## What the person sees

1. In the Script Editor, a click beside a line number puts a red dot there: a breakpoint. Another click takes it away. Today a click on the number itself selects the line (IDE-25), and it still does.
2. When a script reaches that line, or the `breakpoint` command, it stops **before** the line runs. The Script Editor opens at the script with the line marked, and the Debugger palette comes up.
3. The palette has:
   - the handlers running, the newest on top; a click shows that handler's line and variables;
   - the variables of the chosen handler: its parameters, locals, script locals, and the globals it declares, with `it` and `the result`;
   - buttons: **Continue**, **Step Over**, **Step Into**, **Step Out**, and **Stop**.
4. A double-click on a variable changes its value.

Arrays open as a tree, as the arrayEditor shows them (TRV-1). (Not built: the palette says how many keys one has.)

## How a script pauses

The engine runs one script at a time, and the Debugger is itself made of xTalk scripts.
So a pause must let the Debugger's scripts run while another script stands still.

**Decision proposed: pause as a modal stack does (WIN-11).** There, the script that opened the stack is parked, and clicks run as new handlers on top of it until the stack closes. A paused script is parked the same way, until a button of the Debugger lets it go.

| Option | For | Against |
|---|---|---|
| **Park it, as for a modal stack** | The engine and the page already do this; one interpreter; the Debugger is an ordinary stack | The Debugger's handlers run on top of the paused ones, so they must leave no trace |
| A second interpreter for the Debugger | Nothing shared | Two engines must see one set of objects; much more memory; a large change |
| A debugger written in JavaScript | Simple pausing | Not in the native engine; can't be changed by users; breaks "one language" |

## Rules

**Pausing**

- DBG-2 (built): Debugging is a switch of the interpreter, off at first. Only the IDE turns it on. While it is off, `breakpoint` does nothing and the run loop does one extra test for each instruction; that cost is measured before and after (2026-12-31: under 1% on a loop of 3 million turns, within the noise).
- DBG-3 (built): With it on, a script pauses before the first instruction of a line that has a breakpoint, or at `breakpoint`. `breakpoint` must become an instruction; today it compiles to nothing.
- DBG-4 (built): While a script is paused, only the IDE's own stacks get events. Clicks on the person's stacks do nothing, and their timers, `idle`, and socket messages wait. Otherwise other handlers could change what is being looked at.
- DBG-5 (built): What the Debugger runs is put back afterwards: `it` and `the result`, `the target`, the delimiters, the locks, the default stack, and the cursor. While paused, the screen is drawn even when the script had locked it, and the cursor is the arrow.
- DBG-6 (built; also not in `part` definitions, whose lines are of another text): The standard library and the IDE's own stacks are never paused, and stepping goes over them. Otherwise the Debugger could stop itself. A preference may allow the library later, for whoever works on it.

**Stepping**, by line, as the editor shows them

- DBG-7 (built): *Step Into* stops at the next line to run, in whatever handler. *Step Over* stops at the next line of this handler, or of its caller when it ends. *Step Out* stops in the caller. A breakpoint on the way stops sooner.
- DBG-8 (built): Recursion counts: Step Over compares the depth of handlers as well as the line.
- DBG-9 (built): *Stop* ends every running handler as Command-period does (INT-2), including one whose stack has `cantAbort`, since the person asked from the IDE.

**Breakpoints**

- DBG-10 (the engine's part built): A breakpoint belongs to an object and a line. The editor moves it as lines are added or taken away above it. One on an empty line or a comment stops at the next line that runs.
- DBG-11 (built, for the session): They are remembered by the IDE, not saved in the stack, so a stack given to someone else carries none.

**Words for scripts**

- DBG-12 (built): `the executionContexts` (read only), as OpenXTalk documents it: one line for each running handler, the current one last, with the object's long id, the handler's name, the line, and a behavior's long id when it is in one. It works without the Debugger too, and the list of handlers is made from it.

## Left out at first

- Conditional breakpoints: `if x > 3 then breakpoint` already does it.
- `traceDelay`, `traceUntil`, `the watchedVariables`, and pausing when a variable changes.
- Watching a variable for a change; HyperCard's Variable Watcher and Message Watcher. The palette's list of variables is a start on the first.
- Going back a step.
- A debugger in `xt`, in the terminal. The engine's part would serve it.

## Steps

Each ends with its tests, the dictionary, and the spec.

1. **Built, 2026-12-31** (`crates/xt-core/src/interp/debugger.rs`). **The engine pauses.** The switch, breakpoints, `breakpoint`, stepping, and reading and setting the variables of a paused handler, from Rust. Whole-script tests, no screen. `the executionContexts` too. This step is the one that shows whether the plan holds.
2. **Built, 2026-12-31. The page and the Mac app** keep the IDE working while a script is paused, and hold back the person's stacks.
3. **Built, 2026-12-31 (DBG-16). The Debugger palette**: the handlers, the variables, and the buttons.
4. **Built, 2026-12-31 (DBG-17). Dots in the Script Editor**, and the line marked where the script stopped.
5. **Pause on an error.** When a script fails, the error says where, and a Debug button shows the variables as they were. The script can't go on from there, only Stop.

Useful after step 3, as `breakpoint` can be typed into a script.

## Found while building step 1

- The ending of a handler or a loop has the line of the statement before it, so a change of line isn't enough to step by; the compiler marks where each statement begins.
- `repeat while` stops at its line each time round, as it looks at its condition; `repeat with` only once.
- The condition of an `else if` isn't a stop of its own.
- A `wait until` is one stop, however often it looks.

## What MetaCard's debugger does

Read 2026-12-31 in MC IDE 4.1 (X11), none of it run or copied. The engine's side is worked out from what its scripts do.

- **The engine and the IDE talk through messages and a few properties.** `traceBreak` and `trace` (handler, line, position) say where a script stopped, `traceError` that it failed, `traceDone` that it ended. Setting `the traceReturn` lets it go on, with `the traceAbort` it ends, and `the traceStack` says whether to stop at each line. `the breakpoints` is a list of objects and lines.
- **Variables are read by running code in the paused handler**: `the debugContext` picks the handler, and `debugDo` runs a script with its variables. The Message Box does the same, so what is typed there sees the paused handler's variables.
- **The Script Editor is the debugger.** Its Debug menu has Abort, Run, Step Into, Step Over, and Trace (steps by itself, with a delay). A narrow column of dots beside the script holds the breakpoints. The text and the other menus are locked meanwhile.
- **Two small windows** go with it: Execution Contexts, where a click on a handler shows its line and its variables, and Variable Watcher, which also shows arrays by key and can watch a variable.
- Its error window has Script and Debug buttons, as step 5 proposes.
- It has no Step Out, and its Step Over knows a handler by object and name only, so in one that calls itself it stops in the inner call. DBG-7 and DBG-8 do better.

Its stacks can't run here as they are: libreXTalk lacks `the watchedVariables`, `the traceDelay`, and the trace messages (the other words are built since, DBG-13 and DBG-14).

**Decided (maintainer, 2026-12-31):** our own palette, but it works the engine through these same words, not new ones, so that MetaCard's windows could be made to run later, and other people's debuggers too.

- DBG-13 (built 2026-12-31): `debugDo` runs statements in a paused handler, with its variables, `me`, delimiters, and `the result`; `the debugContext` chooses which, by a line of `the executionContexts` or its number. A mistake in them ends only the debugger's own handler.
- DBG-14 (built 2026-12-31): `the breakpoints`, `the traceReturn`, `the traceAbort`, and `the traceStack` work as MetaCard's scripts use them. Those have no word for a step over or out, which its scripts do by looking at each line; ours takes `set the traceReturn to "into"`, `"over"`, or `"out"`, so it needs no new word. They do nothing while debugging is off.
- DBG-15 (built 2026-12-31): `traceBreak` and `traceDone` to the IDE. `traceError` comes with step 5.

## Found while building steps 2 to 4

- The Script Editor comes in front when a script stops, which would change `the topStack`; the order of the windows is put back before the script goes on.
- With debugging on and no breakpoints, a loop runs about 1% slower; with one in another script, about 3%.
- `add f(x) to x` has read x before it calls f, so changing x while paused in f has no effect on the sum.

## What is risky

- **Leaving no trace (DBG-5).** A missed piece of state would make a script behave differently when debugged, which is the worst fault a debugger can have. The test: run scripts with a pause at every line and compare everything they put out with a plain run. Built: the dictionary's examples, 877 of them with 2,104 stops, a handler of the debugger's meddling at each.
- **Changing a script while it is paused.** Applying a script replaces its handlers; the paused one goes on with the old code, so lines marked would be wrong. Proposed: the editor says so, and the marks go until that handler ends.
- **A pause inside a dialog, a modal stack, or a drag.** A drag can't wait in every browser. Proposed: no pausing in the handlers of a drag at first, with a warning in the Console.
- **Code run by `do`** has lines of its own that no editor shows. Stepping goes over it.
- **Speed**, as DBG-2 says.

## To decide

1. **Breakpoints stay out of saved stacks (DBG-11)?** Proposed: yes. The cost: they don't travel with a stack to another computer; a `breakpoint` command does.
2. **Should an error open the Debugger by itself (step 5)?** Proposed: no, a Debug button in the error, since real stacks often have errors a person wants to click past.

## Sources

OXT-Beyond's Dictionary, read 2026-12-31 (docs only): `breakpoint`, `debugDo`, `executionContexts`, `traceReturn`. No IDE stack or script of LiveCode or OpenXTalk was opened, and MetaCard's debugger was read for its design (above).
