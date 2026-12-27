## 12. Build, test, and conventions

```
tools/check.sh quick                # format, engine and stack file tests; short output
tools/check.sh                      # every test that stays off the network
tools/check.sh mac                  # on a Mac: what GitHub's macOS jobs would run
tools/wait-checks.sh 172            # wait for a pull request's checks
cargo build --workspace
cargo test  --workspace            # shell tests run only on Unix
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xt-cli                 # the prompt
cargo run -p xt-cli -- run examples/chunks.xt
cargo run -p xt-cli -- run --allow-shell examples/sysinfo.xt

# WebAssembly (needs rustup targets wasm32-unknown-unknown and wasm32-wasip1, and Node.js)
cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
cargo build -p xt-synth --profile wasm-release --target wasm32-unknown-unknown   # sound banks in the page
cargo build -p xt-database-web --profile wasm-release --target wasm32-unknown-unknown   # databases in the page; on macOS see tools/database.mjs
node --test crates/xt-wasm/js/test.mjs
node --test web/test.mjs
cargo test -p xt-core -p xt-stackfile -p xt-wasm --target wasm32-wasip1
node tools/serve.mjs                # then open http://127.0.0.1:8000/web/
node tools/bundle.mjs               # one file that runs from disk: target/web/librextalk.html
node tools/standalone.mjs --ide      # the IDE as a native app: libreXTalk.app (after the xt-app release build)
node tools/standalone.mjs --ide --one-window   # the same IDE with every stack in one window: libreXTalk One Window.app
node --test web/bundle.test.mjs
node --test web/backend.test.mjs
node --test web/browser.test.mjs   # real clicks in headless Chrome (skipped without Chrome)
cargo test -p xt-core --test dictionary   # the dictionary: headers, coverage, examples, IDE (DIC-1 to DIC-4)
node tools/dictionary.mjs           # the dictionary page: target/web/dictionary.html
node --test web/dictionary.test.mjs
```

- **macOS changes are tested on the maintainer's Mac** (maintainer, 2026-12-26), with `tools/check.sh mac`, before they are merged; CI runs on Linux and Windows.
  GitHub's macOS runners are scarce, and a job no runner takes within about 15 minutes fails without running.
  They run only when asked for: a pull request labelled `macos`, or a run started by hand. Ask for them when something may depend on the macOS version, as theirs is newer (it found speech behaving differently on macOS 26 than on 15).
  `.github/scripts/needs-macos.sh` leaves a warning on a run whose change is about macOS: macOS-specific files (`apps/xt-app/`, `system_colors.rs`, `apple.rs`, `tools/standalone.mjs`), or a changed line of code naming macOS-only things (`target_os = "macos"`, `osascript`, AppKit, WKWebView, ...).
  The test release on main always builds a macOS binary too (maintainer, 2026-12-02: for trying by hand); if that build fails or gets no runner, the release goes out with the others.
  Such failures are not retried.
  Only the newest commit on main gets a test release: a later push cancels an earlier test release run still waiting or building, so a run of merges doesn't fill every runner (2026-12-23); a tag's run is never cancelled.
  The test release also carries the IDE as a native app, zipped (STA-25, maintainer, 2026-12-12): for each system, `librextalk-ide-<system>-<arch>.zip` (a window for each stack), `librextalk-ide-one-window-<system>-<arch>.zip`, and `librextalk-xt-<system>-<arch>`; they aren't signed, so macOS asks before opening one (Control-click, Open).
  Architectures (STA-26, maintainer, 2026-12-13): Linux and Windows `x86_64` and `arm64`, on GitHub's own runners for each (free for public repositories); macOS `arm64`, `x86_64` (built on the Apple Silicon runner), and `universal` (joined with `lipo`).
- **Node.js 24 or newer** for the WebAssembly tests (2026-12-23): Node 22.24 crashed with a segmentation fault partway through `cargo test --target wasm32-wasip1` once the engine had about 1,020 tests, at a different test each run, whether V8 compiled the wasm with Liftoff only or TurboFan only; Node 24 and 26 ran them all. The engine's own wasm memory stayed at 9 MB, so it isn't a leak. CI, Pages, and the test release use Node 24.
- **FreeBSD** (maintainer, 2026-12-22: build only, on main): `.github/workflows/freebsd.yml` builds `xt` and the crates it is made of for `x86_64-unknown-freebsd` with `cross` (pinned, in Docker on a Linux runner) after each push to main or when started by hand, and keeps the program as a workflow artifact.
  It is its own workflow, so a FreeBSD failure never stops the test release, which waits only for CI; nothing runs the tests on FreeBSD.
- **Releases** (maintainer, 2026-12-17): pushing a tag `v<version>` (as `v26.0.0-beta.1`, matching `version` in `Cargo.toml` and `apps/xt-app/Cargo.toml`) runs the test release workflow for it, which publishes that release with the same files and its notes from `docs/releases/<tag>.md`; a label after `-` makes it a pre-release. The IDE app's Info.plist carries the version's numbers. Old test pre-releases are pruned by hand, keeping the first ones, the last of each day, and the newest (maintainer, 2026-12-17).
- **Workflow safety** (audit B-1, B-3, B-4, 2026-12-16): the test release waits for CI's run on the same commit and publishes only if it passed; every action is pinned to a commit hash with its tag in a comment (update both together); CI's token is read-only, and its cargo commands pass `--locked`.
  Dependabot (`.github/dependabot.yml`, maintainer 2026-12-16) checks the pinned actions monthly and opens one grouped pull request with the new commits and tags; Cargo crates are left to `Cargo.lock` and `deny.toml`.
- Tests are whole-script tests in `crates/xt-core/src/tests/`, by topic; `tests.rs` has what they share. They use a `Capture` host that records messages, sleeps, prompts, and scripted answers. Wait tests do not really sleep. A `Silent` host checks the default-deny shell rule. Add a test for every rule.
- **Tests that use the network don't run by default** (maintainer, 2026-12-03): mark them `#[ignore]` with the reason, and let CI run them by name. The Chrome that `tools/cdp.mjs` starts is kept off the network. On the maintainer's Mac, run network tests only with their approval.
- Style: plain Rust, owned `String`s and `Vec`s where it keeps the code simple, no `unsafe` outside small modules that talk to the operating system (each use with a `SAFETY` comment; never in the engine; maintainer, 2026-12-26), no `unwrap` in library code except where an invariant is documented. Comments explain why. Spec rule IDs (`CHK-4`, `HND-12`) appear in comments where a rule is implemented.
- Errors are `XtError` with a human message. Syntax errors carry line and column and the CLI prints the source line with a caret.
- Do not add dependencies to `xt-core` without discussion.
  The CLI depends on `rustyline` (MIT); `xt-compress` on `miniz_oxide` (MIT OR Zlib OR Apache-2.0) and its `adler2`.
  `deny.toml` lists every third-party crate by name and version (`[bans] allow`): add new ones there, with their licenses in a comment.
- When behavior changes, update the spec document, the tests, `README.md`, the examples, and **the dictionary** (`docs/dictionary/`) together.
- **Where words come from** (maintainer, 2026-12-12): `docs/syntax-origins.md` lists each word's first dialect and version, what it does, and libreXTalk's status (built, planned, not planned), the missing ones too; update it when a word is checked, added, or found missing, and cite the source in `CLEANROOM.md`. New syntax needs a dictionary entry, or `cargo test` fails (DIC-2).
- **The user guide** (`docs/guide/`, GDE-1, maintainer 2026-12-11) is short, task-based chapters for people using libreXTalk, linking to the dictionary for details. When a user-visible feature lands, add a paragraph and an example to its chapter. Its examples run as tests and its links are checked (`cargo test -p xt-core --test dictionary`). No chapters for unsettled areas.
  Help > User Guide (GDE-2, maintainer 2026-12-23) shows it as one page, `guide.html`, made by `tools/guide.mjs` as the dictionary's is (`node tools/guide.mjs`); the bundle and the Pages site write it beside the IDE's page, `tools/serve.mjs` serves it, and the native IDE carries it (`XT_GUIDE_TEXT`). Links into the dictionary go to `dictionary.html`, and the dictionary's links into the guide come back.

**Known fragile spots to check first if compilation fails**: nested constant tables and lifetimes in `parser.rs` (`LEVELS`), the `Base<'_>` and borrowed `&ChunkSel` lists in `compile.rs` (`flatten_target`), borrow-checker interactions in `interp.rs` (`try_catch`, `call`, `find_object`, `pass_message`, the `DoShell` polling), the `try_parse_object` and `try_parse_chunk` backtracking in `parser.rs`, and the `rustyline` version in `crates/xt-cli/Cargo.toml` (written as `"18"`; run `cargo add rustyline` if the API moved).

---

