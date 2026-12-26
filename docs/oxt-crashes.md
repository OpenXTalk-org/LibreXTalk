# OXT-Beyond crashes seen while testing

To report to OXT-Beyond's maintainer, Seth, with the errors in `docs/oxt-dictionary-notes.md` and the odd behavior in `docs/oxt-quirks.md` (maintainer, 2026-12-26). Each gives the steps, what is known, and what isn't.
Add one here whenever OXT-Beyond quits during a test (maintainer, 2026-12-26).

## `relayer` that puts a group inside itself (reproduced 2026-12-26, every time)

- **Version:** OXT-Beyond 0.2.9 (build 2026.1210.404, engine 9.7.1-BeyondEngine), macOS 15.7.9, Apple Silicon. The code was run through its Claude bridge, not tried from the Message Box.
- **Steps:** in a new stack, run this. OXT-Beyond quits at once, and the `try` doesn't help:

  ```
  create button "b"
  create button "c"
  group button "b" and button "c"
  set the name of last group to "G"
  try
    relayer group "G" to front of group "G"
  end try
  ```

  Ending with `relayer group "G" before button "c"`, a control inside the group, crashes it too. Each was run once, alone, with nothing else running.
- **What macOS reports:** SIGSEGV as the main thread's stack runs out. Two places in the engine (offsets 1601420 and 1318744 in the program) call each other without end.
- **Likely cause (a guess from the outside):** the group becomes its own owner, so whatever then follows the owners, or the contents, never ends.
- **Suggested fix:** refuse to move a group into itself or into anything it holds, with an error a `try` can catch. libreXTalk does: "a group can't go inside itself".
- **First seen:** 2026-12-25, 17:59, in a longer test with the first of these among other `relayer` commands that make no sense.
- **Reports on the maintainer's Mac,** in `~/Library/Logs/DiagnosticReports/`: `OXT-Beyond-2026-12-25-175949.ips`, and two of 2026-12-26 from 9:03 on, one for each command.

## Enter with a default button (2026-12-11, once, not repeated)

The steps are in `docs/oxt-dictionary-notes.md`, under `default` and `defaultButton`. No crash report from it was found on 2026-12-26.
