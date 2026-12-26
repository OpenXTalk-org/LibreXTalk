# OXT-Beyond crashes seen while testing

To report to OXT-Beyond's maintainer, Seth, with the errors in `docs/oxt-dictionary-notes.md` and the odd behavior in `docs/oxt-quirks.md` (maintainer, 2026-12-26). Each gives the steps, what is known, and what isn't.
Add one here whenever OXT-Beyond quits during a test (maintainer, 2026-12-26).

## `relayer` with cases that make no sense (2026-12-25, once, not repeated)

- **Version:** OXT-Beyond 0.2.9 (build 2026.1210.404, engine 9.7.1-BeyondEngine), macOS 15.7.9, Apple Silicon, code run through its Claude bridge.
- **What happened:** it quit at 17:59 while this test ran. macOS's report shows the main thread calling the same two places in the engine over and over until the end of the recorded calls, as an endless recursion does.
- **The test:** four buttons, `b` and `c` in group `G`. Some valid `relayer` commands ran first, then these, each in a `try`, with every control's owner listed after each:

  ```
  relayer button 1 to front of button 2
  relayer group 1 to front of group 1
  relayer button 1 before button 1
  relayer button 1 after this card
  relayer button 1 before layer 99
  relayer button 1 to front of layer 2
  relayer button 1 before this stack
  relayer card 1 to front of this card
  relayer group 1 before button "c"
  ```

- **Not known:** which line did it, as the test's output was lost.
  Likely ones (a guess) are `relayer group 1 to front of group 1` and `relayer group 1 before button "c"`: both put a group inside itself, and anything that then follows the owners never ends.
- **To pin it down:** run those two alone, one at a time, in a new stack, with nothing unsaved open.
- **macOS's report:** `~/Library/Logs/DiagnosticReports/OXT-Beyond-2026-12-25-175949.ips` on the maintainer's Mac.

## Enter with a default button (2026-12-11, once, not repeated)

The steps are in `docs/oxt-dictionary-notes.md`, under `default` and `defaultButton`. No crash report from it was found on 2026-12-26.
