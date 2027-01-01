# libreXTalk

<img src="web/icon/librextalk-256.png" alt="A robot's hand writing on a stack of cards, with the letters LXT in neon" width="128">

A clean-room, permissively licensed xTalk interpreter and runtime written in Rust: a headless engine with a command prompt, a WebAssembly build that runs in web pages, and a design for pluggable GUI backends.

**Try it in a browser:** https://openxtalk-org.github.io/LibreXTalk/ (a test build of `main`; `librextalk.html` there is the same page as one file for offline use).

**The dictionary:** every command, function, property, message, and keyword built so far, with the layer that implements it and examples that are tested: https://openxtalk-org.github.io/LibreXTalk/dictionary.html (source in [`docs/dictionary/`](docs/dictionary/)). In the web IDE, Help > Dictionary opens it in a window of its own.

    cargo run -p xt-cli                       # the prompt
    cargo run -p xt-cli -- run examples/countdown.xt
    cargo test

Inside the prompt, type `:help`. The up and down arrows recall earlier lines (kept in `~/.xt_history`).

## Layout

- `crates/xt-core`
  - `lexer.rs`: text to tokens (no keywords, newlines are tokens)
  - `parser.rs`: tokens to a syntax tree
  - `compile.rs`: syntax tree to bytecode
  - `builtins.rs`: built-in functions (numbers, text, time, parameters)
  - `objects.rs`: the arena of stacks, cards, and controls, with their properties
  - `shell.rs`: running shell commands, blocking or on a worker thread
  - `chunk.rs`: finding and replacing characters, words, items, and lines
  - `interp.rs`: the virtual machine, with its own call stack
  - `tests/`: whole-script tests, by topic
- `crates/xt-stackfile`: stack files. It turns a stack (as a plain `PartNode` tree from the engine) into `.xtstack.html` text and back.
- `crates/xt-wasm`: the engine as a WebAssembly module, with `js/xt.mjs` for web pages and Node.js. Build it with `cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown` and test it with `node --test crates/xt-wasm/js/test.mjs`.
- `web/`: the browser host page. Build the engine (above), run `node tools/serve.mjs`, and open http://127.0.0.1:8000/web/ to run scripts with real dialogs and save stacks in the browser.
- `web/backend.mjs`: the HTML5 backend and window manager. In a web page there is no window manager, so each open stack is drawn as a window (Linux-style title bar, light or dark) on the page's Screen: drag to move, click to bring forward, close; palettes float above, and a modal window dims the rest. Inside, cards show real buttons, fields, checkboxes, scrollbars, images, and graphics; clicks send `mouseUp`, and typing updates a field's text.
- `tools/bundle.mjs`: builds `target/web/librextalk.html`, the same page with the engine inside it, which opens straight from disk with no server.
- `crates/xt-cli`: the `xt` program. It supplies a `Host` that prints to the terminal, asks for dialog replies, and reads and writes stack files.

## Why bytecode

`wait` has to pause a script in the middle of a handler, even one called from
inside an expression, and resume later without blocking the host. A VM with
its own frame stack can do that. A tree-walking interpreter that uses Rust's
call stack cannot.

## Shell access

    put shell("uname -m")                   -- waits, returns the output
    do "sleep 2; date" as bash              -- pauses only the script
    put it                                  -- the output
    put the result                          -- the exit status

Scripts run with the same power you have, so shell access is off unless the
host allows it. The prompt allows it. `xt run file.xt` needs `--allow-shell`.

## Warnings

    put "[" & word 9 of "a b" & "]"         -- shows [] : no such word

As in HyperCard, LiveCode, and OpenXTalk, a chunk that doesn't exist reads
as empty, and the script goes on; `the result` is not changed. To find such
slips, ask for warnings: `xt run --warnings file.xt`, or `:warnings` at the
prompt, prints them with the handler and line. In a browser they go to the
console. Two commands (or two functions) with the same name in one script also
give a warning; the first one is used.

## Objects

    create button "OK"                       -- it holds button id 3 of stack id 1
    set the rect of button 1 to "10,20,110,50"
    create field "msg"
    put "hello" into field "msg"
    set the script of button 1 to "on mouseUp; put clicked; end mouseUp"
    send mouseUp to button 1                 -- the script's handler runs

In a web page, parts get `mouseDown`, `mouseStillDown`, `mouseUp`, `mouseEnter`, and `mouseLeave`, and fields `openField`, `closeField`, `exitField`, `keyDown`, and `returnInField`; a `keyDown` handler that doesn't pass the message refuses the key. `the mouseLoc`, `the clickLoc`, and `the mouse` say where the pointer is.

`:objects` at the prompt lists the stacks, cards, and controls. Ids are numbered per stack, so a reference names its stack; `button id 3` alone means the current stack.

`part`, `control`, and `widget` mean any control (`the number of controls`, `part 2`). `create audioClip "beep"` and `create videoClip` make clips, which belong to the stack and have no rect.

## Arrays

    put "Madrid" into capitals["Spain"]
    put 3165000 into capitals["Spain"]["population"]   -- nested
    put the keys of capitals                           -- one per line
    repeat for each key country in capitals
      put country & ": " & capitals[country]
    end repeat
    if capitals is an array then put the number of elements in capitals
    delete variable capitals["Spain"]

Literals work as in LiveCode 10:

    put {"name": "Ada", "langs": ["xTalk", "Rust"]} into tUser
    put tUser["langs"][2]                              -- Rust

Older xTalks build arrays with `split`, which works too:

    put "name:Ada" & return & "lang:Rust" into tData
    split tData by return and colon                    -- tData["name"] is Ada
    combine tData by comma and "="                     -- lang=Rust,name=Ada

JSON reads into arrays and writes back out, prettified or minified, and works on objects too:

    put JSONToArray(tJSON) into tData
    put ArrayToJSON(tData, "", true)                   -- prettified
    put the JSON of tData                              -- minified
    put the prettified JSON of the properties of button "OK"

Custom properties can hold arrays too, and saving the stack keeps them:

    set the scores of button "Board" to {"Ada": 120, "Grace": [95, 110]}

Keys ignore case, and `a[1]` is the same element as `a["1"]`. An array where text is expected is empty. Arrays are copied, not shared, when put into another variable or passed to a handler.

## Menus

    create menu "View"                                   -- a menu in the stack's menubar
    put "Ruler,Grid" into menu "View" with menuMessages "showRuler,showGrid"
    set the checkMark of menuItem "Ruler" of menu "View" to true
    set the commandChar of menuItem "Grid" of menu "View" to "G"
    doMenu "Grid"                                        -- as if chosen

Menu buttons work as in LiveCode too: a button whose `style` is `menu` lists its items in its `text` (`-` for a separator, `(` to disable, `!c` for a check, `/X` for a shortcut, tabs for submenus), and choosing one sends `menuPick`. In the browser, Command or Control plus the letter chooses an item.

## Do and value

    put 2 into x
    do "add 3 to x"                  -- x is 5: the code runs right here
    put value("x * 10")              -- 50

## Messages later

    on tick
      put the seconds
      send tick to me in 1 second            -- again in a second
    end tick

`the result` after `send ... in` is the message's id: `cancel` it to stop. `the pendingMessages` lists the messages waiting. A script run with `xt run` keeps going until none are left.

## Binary data

    put base64Decode("iVBORw0KGgo=") into tHeader      -- binary data
    put the number of bytes in tHeader                 -- 8
    put byteToNum(byte 2 of tHeader)                   -- 80, a "P"
    put textDecode(textEncode("héllo", "UTF-8"), "UTF-8")
    put compress(tBigText) into tPacked                -- gzip, as LiveCode does
    put decompress(tPacked) is tBigText                -- true

## JavaScript (in a browser)

    do "document.title" as javascript              -- runs in the page
    put the result                                 -- the value of the last expression

## Standalone apps (web)

    cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
    node tools/standalone.mjs Game.xtstack.html     # writes Game.html

`Game.html` is one file holding the stack, the engine, and a player page: open it in any current browser, offline, and the stack runs by itself. In the single-file page (`node tools/bundle.mjs`, or the public test build), **File > Download as Standalone** builds the same file in the browser, from the front stack as saved.

## Standalone apps (native)

    cargo build --release --manifest-path apps/xt-app/Cargo.toml
    node tools/standalone.mjs --native Game.xtstack.html   # Game.app, Game.exe, or Game
    node tools/standalone.mjs --native --icon Game.icns Game.xtstack.html   # a Mac app with its own icon
    node tools/standalone.mjs --ide                        # the IDE itself: libreXTalk.app
    node tools/standalone.mjs --ide --one-window           # the IDE in one window: libreXTalk One Window.app

The same page in a native window, using the system's own web view (WKWebView on macOS, WebView2 on Windows, WebKitGTK on Linux; on Linux install `libwebkit2gtk-4.1-dev` to build). Build it on the system it is for. With `--ide` the app is the development environment, each stack in a window of its own and Help > Dictionary inside. In a native app, file dialogs are the system's, scripts can read and write files on the disk, and on macOS and Linux the stack's menubar is the system's.

## Files

    answer file "Read which file?"                 -- the person chooses
    put url ("file:" & it) into tText              -- text
    put url ("binfile:" & it) into tData           -- bytes
    put tText into url "file:copy.txt"             -- allowed by default; under a lowered user level, only chosen files
    put url "https://example.org/data.json" into tJSON   -- xt and the app use the system's curl
    load url "https://example.org/big.json" with message "came"   -- in the background

## Numbers

    set the numberFormat to "0.00"     -- for the rest of this handler
    put 1 / 3                          -- 0.33
    put 2 ^ 10 && exp2(10) && log10(1000)   -- 1024 1024 3

## Dates and times

    put the long date                  -- Sunday, November 29, 2026
    put the time                       -- 3:05 PM
    put "11/29/26" into d
    convert d to dateItems             -- 2026,11,29,0,0,0,1
    add 40 to item 3 of d
    convert d to abbreviated date      -- Fri, Jan 8, 2027
    if tWhen is a date then sort lines of tLog datetime

## Switch

    switch tCommand
      case "Save"
      case "Save As"              -- falls through to the next case
        put "saving"
        break
      default
        put "unknown:" && tCommand
    end switch

## Locals and loops

    local sClicks = 0                  -- in an object's script: kept between messages
    on mouseUp
      add 1 to sClicks
      repeat for each word w in field "Notes"
        put w
      end repeat
    end mouseUp

## Property handlers

    getProp doubled                 -- in the script of button "Score"
      return the points of me * 2
    end doubled

    setProp points pValue           -- checks a value before it is stored
      if pValue < 0 then exit points
      pass points                   -- passing stores it
    end points

Reading or setting a custom property sends `getProp` or `setProp` along the object's message path, as in LiveCode. Built-in properties such as `rect` don't.

## The standard library

Some of the language is written in xTalk itself: handlers built into the engine that come after your own in the message path, so yours always win.

    put the systemAppearance        -- light or dark (also the sysAppearance)
    put the systemVersion           -- 15.1 on macOS
    doMenu "Next"                   -- the library carries out the Go-menu items

`the NAME` calls a function named NAME, so a handler `function moonPhase` can be used as `the moonPhase`. Type `:library` at the prompt to list the library's handlers.

## Colors

    set the backColor of button "OK" to "navy"            -- X11 names, as in MetaCard
    set the foreColor of field 1 to "#336699"
    set the hiliteColor of field 1 to "1.0,0.5,0,0.8"     -- ratios with alpha, as in LCB
    set the stackAppearance of this stack to "dark"       -- or light, or system

The usual synonyms work too: `textColor` and `foregroundColor`, `backgroundColor`, `highlightColor`, and British `colour` spellings. Every part has `foreColor`, `backColor`, `hiliteColor`, `borderColor`, `topColor`, `bottomColor`, `shadowColor`, and `focusColor`. An empty color inherits from the part's owner: its groups, card, background, and stack, and finally from the built-in light or dark theme, by the role it plays (a button's face, a field's surface, a card's window). `the effective backColor of button 1` gives the color actually used, and `the effective stackAppearance` gives `light` or `dark`. When the system switches between light and dark, stacks set to `system` redraw in the new look and the current card gets `systemAppearanceChanged`.

## Painting

    choose brush tool
    set the brush to 210003               -- a tonal brush: bristle fan
    set the brushHardness to 40           -- with brushSpacing and brushOpacity
    set the brushPattern to 22            -- paint MetaCard's pattern 22, tiled
    drag from 10,10 to 120,40             -- paints into the image under it

The paint tools paint into images' pixels, by hand or by `drag`. The brushes are MetaCard's 36 and libreXTalk's 12 tonal ones (210001 chalk to 210012 cloud), which cover parts of pixels; any image can be a brush too. The Brush Settings palette sets hardness, spacing, and opacity; `brushPattern` paints a picture tiled. As in HyperCard, the lasso selects exactly the pixels you draw around and keeps that shape, with marching ants around them rather than a rectangle; drag it to move them, or press Delete to clear them. See the [painting chapter](docs/guide/02-painting.md) and the [`brush` entry](docs/dictionary/brush.property.md).

## User levels

    put the userLevel                  -- 1 Browsing ... 5 Scripting, 6 Advanced
    set the userLevel to 1             -- the person can click, not type

By default nothing is restricted (level 6). The level is for an educator, say, to set on purpose: `xt --max-user-level 2`, or `librextalk.html?maxUserLevel=2` in a browser, sets the highest level, and a stack can't raise itself above it. As in HyperCard, levels 1 to 5 limit what the person can do; level 6 allows powers HyperCard never had, such as files the person didn't choose and web addresses (shell commands also need `xt --allow-shell`).

## Where am I running?

    put the platform        -- macOS, Windows, Linux, Unix, iOS, Android, HTML5
    put the processor       -- X86_64, Arm64, X86, Arm, PowerPC, JS
    put the environment     -- command line (xt), browser (a web page)

## Dialogs

    answer file "Open which?" of type "txt" or "md"   -- the path in it
    ask file "Save as:" with "notes.txt"
    answer folder "Where?"
    answer color with "red"

Cancelling leaves `it` empty and sets `the result` to `Cancel`. In the terminal you type the path or color; Return accepts the suggestion.

## Stack files

    save this stack as "demo.xtstack.html"
    save this stack                          -- again, to the same file
    open stack "demo.xtstack.html"           -- and go to its first card

A `.xtstack.html` file is an ordinary web page, so it opens in a browser and shows small diffs in version control. Each object is an `xt-` element (`<xt-button id="7" name="OK" rect="10,10,90,34">`), scripts sit in `<script type="text/x-xtalk">` blocks, and a field's text is one `<p>` per line. The binary `.xtstack` form is planned.

## License

libreXTalk is licensed under either of

- the MIT license ([LICENSE](LICENSE)), or
- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)),

at your option, except for the icons, cursors, and patterns in `web/pictures/metacard.tsv`, which are from the MetaCard IDE and have [its X11 license](web/pictures/metacard.tsv). Unless you explicitly state otherwise, any contribution you submit for inclusion in libreXTalk is licensed the same way, without any additional terms or conditions.

libreXTalk is a clean-room implementation; [CLEANROOM.md](CLEANROOM.md) records the rules and every source used.
