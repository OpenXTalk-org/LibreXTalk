//! Compiles syntax trees into bytecode for the VM.
//!
//! Each handler becomes a flat list of `Op`s. Control flow is jumps, and
//! expressions use a value stack. Because a running handler is just data
//! (a program counter and a stack), the VM can pause in the middle of any
//! handler, even one called from inside an expression, and resume later.

use crate::ast::*;
use std::rc::Rc;

/// The owner as a full reference, for an owner used as an object (SYN-7).
/// A name with spaces no script can write.
pub(crate) const OWNER_REF: &str = "xt owner ref";

/// What `Op::Print` prints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Printed {
    /// The object whose reference is on the stack.
    Object,
    /// The current stack's cards, or its marked ones.
    Cards(bool),
    /// As many cards as the number on the stack, from the current one on.
    Count,
}

#[derive(Debug, Clone)]
pub enum Op {
    /// Push a literal.
    Push(String),
    /// `is [not] strictly <kind>` (TYP-3).
    IsStrictly {
        kind: ValueKind,
        negate: bool,
    },
    /// `as <kind>` (TYP-4).
    As(ValueKind),
    /// No value (TYP-3): what a handler gives back with no `return`, and a
    /// local declared without a value. Empty text that is strictly nothing.
    PushNothing,
    /// Push the value of a variable or constant.
    Load(String),
    /// Push `the result`.
    The(String),
    /// Pop a value into a variable.
    Store(String),
    StoreBefore(String),
    StoreAfter(String),
    /// Declare a global variable in the current handler.
    Global(String),
    /// Pop a value and declare a local with it, unless already declared (VAR-1).
    Local(String),
    Neg,
    Not,
    /// Pop two values, push the result.
    Bin(BinOp),
    /// Pop a value and show it in the message box.
    Message,
    Jump(usize),
    /// Pop a boolean and jump if it is false.
    JumpIfFalse(usize),
    /// Call a handler with `argc` arguments from the stack.
    Call {
        name: String,
        argc: usize,
        value: bool,
        /// For each argument that is a plain variable, its name, so a
        /// reference parameter (`@p`) can give its value back (HND-16).
        /// `None` when no argument is a variable.
        refs: Option<Rc<[Option<String>]>>,
    },
    /// Pop the return value and leave the handler.
    Return,
    /// `return ... for value|error` (HND-18): as `Return`, but the value
    /// goes to the caller's value or `it`, or to `the result`.
    ReturnFor {
        error: bool,
    },
    /// Stop every running handler.
    ExitToTop,
    /// Pop a number and pause for that long.
    Wait(WaitUnit),
    /// Pause for one tick and let the host run; with `messages`, its
    /// events may run meanwhile (CTL-14).
    Yield {
        messages: bool,
    },
    /// Pop a number and push the time that long from now, in seconds
    /// (CTL-14).
    Deadline(WaitUnit),
    /// Until the time on top of the stack, pause with events taken
    /// meanwhile, coming back here after each; then pop it (CTL-14).
    WaitDeadline,
    /// Pop the selector operands (see `SelShape`), then the source text, and
    /// push the chunk.
    Chunk {
        kind: ChunkKind,
        shape: SelShape,
    },
    /// Pop a text and push how many chunks of this kind it has.
    Count(ChunkKind),
    /// Put a value into a chunk of a variable. The value is on the stack
    /// below the operands of each step.
    PutChunk {
        name: String,
        steps: Vec<(ChunkKind, SelShape)>,
        placement: Placement,
    },
    /// Pop a value and set a global property.
    SetProp(String),
    /// A property of a chunk of a field (STY-3): the field's reference, then
    /// each step's operands, are on the stack.
    ChunkProp {
        name: String,
        steps: Vec<(ChunkKind, SelShape)>,
    },
    /// (No steps: the selection's, with nothing on the stack for it, STY-9.)
    /// Set one (STY-3): the value, the field's reference, then each step's
    /// operands, are on the stack.
    SetChunkProp {
        name: String,
        steps: Vec<(ChunkKind, SelShape)>,
    },
    /// Delete a chunk of a variable. The operands are those of `PutChunk`,
    /// without the value.
    DeleteChunk {
        name: String,
        steps: Vec<(ChunkKind, SelShape)>,
    },
    /// Start a try block. If an error happens, jump to `catch_at` and store
    /// the error message in `var` (unless it is empty).
    TryBegin {
        catch_at: usize,
        var: String,
    },
    /// The try block finished without an error.
    TryEnd,
    /// Pop a value and raise it as an error.
    Throw,
    /// Push the reference to `me`.
    MeRef,
    /// Push the reference to `the target`.
    TargetRef,
    /// SEL-12: the field the text selection (true) or `find` (false) is in.
    RangeFieldRef(bool),
    /// Push the reference to a template object, making it if need be (TPL-1).
    TemplateRef(ObjKind),
    /// `reset the templateButton` (TPL-2).
    ResetTemplate(ObjKind),
    /// `measureText(text, object, mode)` (MSR-2): pops the object's
    /// reference, the mode, and the text; pushes the measure.
    MeasureText,
    /// A snapshot (SNP-1): pops the object's reference, the size, and the
    /// rect; pushes the PNG file. Whether its graphic effects show.
    Snapshot(bool),
    /// Push the reference to `this card`, `this stack`, or `this background`.
    ThisRef(ObjKind),
    /// `this card of <object>`: pops the object reference (OBJ-27).
    ThisOfRef(ObjKind),
    /// Pop the number, name, or id (for `At` and `Id`) and then the container
    /// reference (if `has_of`), and push the reference to the object found.
    FindObj {
        kind: ObjKind,
        shape: ObjShape,
        has_of: bool,
        /// Only objects of this scripted kind (PRT-2).
        part: Option<String>,
        /// `card field 1` or `bg field 1` (OBJ-30): `Card` or `Background`.
        layer: Option<ObjKind>,
    },
    /// Pop a reference. Push a field's text, or the reference itself for any
    /// other kind of object.
    ObjValue,
    /// Pop a reference to a field and push its text.
    ObjText,
    /// Pop a reference and push one of its properties.
    GetProp(String),
    /// Pop a reference and then a value, and set a property.
    SetObjProp(String),
    /// Mark or unmark every card of the stack (MRK-2).
    /// `print` (PRN-1): what to print, if it is on the stack, over where it
    /// goes on the page and its two corners.
    Print(Printed),
    /// `open printing` and the rest (PRN-2).
    Printing(Printing),
    /// Below the options, the file (PRN-6).
    PrintToPdf,
    MarkAll(bool),
    /// Begin going through the cards for `mark cards where` (MRK-3).
    MarkStart,
    /// Make the next card the current one, quietly, and push whether there
    /// was one. After the last, the card from before is current again.
    MarkNext,
    /// Mark or unmark the card `MarkNext` went to.
    MarkThis(bool),
    /// Pop the field, if any, and the text; mark the cards that have it.
    MarkFinding {
        on: bool,
        mode: FindMode,
        in_field: bool,
    },
    /// Count the objects of a kind. Pops the container reference if `has_of`.
    CountObjs {
        kind: ObjKind,
        has_of: bool,
        /// Only objects of this scripted kind (PRT-2).
        part: Option<String>,
        /// `card field 1` or `bg field 1` (OBJ-30): `Card` or `Background`.
        layer: Option<ObjKind>,
    },
    /// Make an object. Pops the widget kind, the parent reference, then
    /// the name, each if present.
    CreateObj {
        kind: ObjKind,
        has_name: bool,
        has_parent: bool,
        /// An instance of this scripted kind (PRT-2).
        part: Option<String>,
        /// `create widget ... as <kind>` (OXT-9): the kind's stand-in if it
        /// has one (WID-3), else a part that keeps the kind.
        widget: bool,
    },
    /// Pop a reference and delete the object.
    DeleteObj,
    /// Pop a card and a group, and put the group on the card or take it off.
    PlaceGroup {
        on: bool,
    },
    /// Pop a reference, change the current card, and push the references of
    /// the new and then the old card (empty if nothing changed).
    GoTo,
    /// `go back`, `go forth` (HIS-2): pop how many cards; then as `GoTo`.
    GoHistory(crate::history::Step),
    /// Push whether `log` runs: the logMessage isn't empty (LOG-1).
    Logging,
    /// `clear` (SEL-20).
    ClearSelected,
    /// Pop a stack reference; `compact` checks only that (CMP-2).
    Compact,
    /// Pop a stack and read its file (RVT-1): push the stack to close, or
    /// skip the four ops that follow.
    RevertRead,
    /// Put the stack just read in the place of the old one, and push it.
    RevertSwap,
    /// Pop a file's name and a place in it (STR-9).
    Seek {
        relative: bool,
    },
    /// Pop a reference and a message name, and send the message.
    Send,
    /// Pop a reference (empty for `me`) and a message; run its handler in
    /// that object, as the caller's (CAL-1).
    CallHandler,
    /// Pop the object (if any) and the code; run JavaScript (JS-1).
    DoJavaScript {
        in_object: bool,
    },
    /// Pop xTalk text and run it in the current handler's variables (DO-1).
    DoScript,
    DebugDo,
    /// Like `Send`, but later: also pops the delay (TMR-1).
    SendLater(WaitUnit),
    /// Pop a message id and cancel that timer (TMR-3).
    Cancel,
    /// Pop the data and the formats; decode into these variables and push
    /// how many were filled (BIN-11).
    BinaryDecode(Vec<String>),
    /// Pop the pattern and the text; put what its groups matched, or with
    /// `places` where, into these variables, and push whether it matched
    /// (REX-2).
    Match {
        places: bool,
        vars: Vec<String>,
    },
    /// `select`: pops the field, then the range ends (as `has_to` and
    /// `chunk` say) (SEL-1). `None` for `select empty`.
    Select(Option<(Option<ChunkKind>, bool, Option<bool>)>),
    /// Select a chunk within a chunk of a field (SEL-1); the operands are
    /// those of `ChunkProp`.
    SelectChunk {
        steps: Vec<(ChunkKind, SelShape)>,
        point: Option<bool>,
    },
    /// Select this many objects, whose references are on the stack.
    SelectObjects(usize),
    /// Pop this many references and group them (GRP-1).
    Group(usize),
    Ungroup {
        given: bool,
    },
    /// Pop the name, if any, and the object; push messages for `SendOpening`.
    CloneObj {
        invisible: bool,
        named: bool,
    },
    /// Pop the place, if any, and the objects; none for the selected ones.
    CopyObj {
        count: usize,
        to: bool,
        cut: bool,
    },
    /// Push messages for `SendOpening`.
    Paste,
    /// A socket command (SCK-1): its values are on the stack in the order
    /// the statement gives them. A read without a message pushes the data.
    /// A file, process, or standard stream command (STR-1 to STR-5).
    Stream(StreamOp),
    Socket {
        kind: SocketOp,
        has_until: bool,
        has_count: bool,
        has_message: bool,
    },
    /// Pop a path and make that folder through the host (URL-5).
    CreateFolder,
    /// SYS-2: the new path is on top, the old one below it.
    RenamePath,
    /// URL-13: the data, then the address; gives what the site answered.
    PostUrl,
    DeleteUrl,
    DeletePath {
        folder: bool,
    },
    /// Pop a value and put it into, before, or after the selection (SEL-6).
    PutSelection(Placement),
    /// Pop an object: a field gets the insertion point after its text;
    /// other objects keep no keyboard focus here yet (SEL-5).
    Focus,
    /// EVT-21: the control on the stack follows the pointer.
    Grab,
    /// `find`: pops the field (if any) and the text; pushes the new and
    /// old card for `closeCard` and `openCard`, as `GoTo` does (FND-1).
    Find {
        mode: FindMode,
        in_field: bool,
    },
    /// Queue a visual effect for the next card change (VFX-2).
    VisualEffect(String),
    /// Play a visual effect now, on the current card (VFX-3).
    ShowEffect(String),
    /// Pop a visual effect's name, add `words`, and play it `now` or queue
    /// it (VFX-11).
    ComputedEffect {
        words: String,
        now: bool,
    },
    /// Beep, popping how many times if `true` (SND-1).
    Beep(bool),
    /// `quit`, popping the exit code if `true` (QIT-1).
    Quit(bool),
    /// Pops a point; clicks there with these keys down (EVT-7).
    ClickAt(Vec<String>),
    /// Pops the end point and the start point; drags (EVT-8).
    Drag(Vec<String>),
    /// Hand the host this warning and go on (WIN-18).
    Warn(String),
    /// `play`: pops the sound, then the tempo and notes if there (SND-2).
    Play {
        kind: ClipKind,
        looping: bool,
        has_tempo: bool,
        has_notes: bool,
    },
    /// `play stop` (SND-2).
    PlayStop,
    /// Set the lockScreen (SCR-1).
    LockScreen(bool),
    /// Pop the rect the next effect plays in, and lock the screen (VFX-16).
    LockScreenIn,
    /// Pop an object whose rect it is instead (VFX-17).
    LockScreenFor,
    /// `lock` or `unlock` messages, moves, and the like (LCK-1 to LCK-9).
    Lock(String, bool),
    /// Pop a pattern and a text or array; push what of it matches (`true`)
    /// or what doesn't (FLT-1, FLT-2). The last flag is `regex` (REX-4).
    Filter(FilterWhat, bool, bool),
    /// Pop what `filter ... where` goes through (FLT-3): keep it in `whole`,
    /// and what is tested, one by one, as a list in `pieces`.
    FilterSplit {
        what: FilterWhat,
        whole: String,
        pieces: String,
    },
    /// Push what of `whole` passed: `passed` is a list of true and false.
    FilterJoin {
        what: FilterWhat,
        whole: String,
        pieces: String,
        passed: String,
    },
    /// Pop the target, then the control: move the control there (LYR-1).
    /// `layer` is whether the target is a layer's number.
    Relayer {
        place: LayerPlace,
        layer: bool,
    },
    /// Send the messages `GoTo` or `Find` left on the stack, one after
    /// another: `closeCard`, `openStack`, and the like (WIN-12).
    SendOpening,
    /// End this handler and send the message on to the next object in the path.
    Pass(String),
    /// Pop a reference to a field and a value, and put the value into the field.
    PutObject(Placement),
    /// Pop a script and run it with the named shell. The handler pauses until
    /// the command finishes, but the host keeps running. The output goes to
    /// `it` and the exit status to `the result`.
    DoShell {
        shell: String,
    },
    /// Pop `buttons` labels and a prompt, ask the host, and store the choice in `it`.
    Answer {
        buttons: usize,
    },
    /// The next `Answer` or `Ask` shows this picture (DLG-5).
    DialogIcon(DialogIcon),
    /// Pop a place (if there is one), `buttons` labels, a list and a prompt;
    /// ask the host to have lines chosen (PCK-1).
    Pick {
        multiple: bool,
        buttons: usize,
        has_at: bool,
    },
    /// Pop a default (if there is one) and a prompt, ask the host for text,
    /// and store the reply in `it`.
    Ask {
        has_default: bool,
    },
    /// Pop the type filters, then the default and the prompt if present,
    /// ask the host to show the dialog, and store the choice in `it`.
    Dialog {
        form: DialogForm,
        has_prompt: bool,
        has_default: bool,
        types: usize,
    },
    /// Pop `depth` keys and push that element of the variable's array, or
    /// empty if there is none (ARR-1).
    LoadElement {
        name: String,
        depth: usize,
    },
    /// Pop `depth` keys, then a value, and store the value in that element,
    /// making the variable (and any array on the way) an array if it is not
    /// one yet (ARR-2). Before and after join text to the element's text.
    StoreElement {
        name: String,
        depth: usize,
        placement: Placement,
    },
    /// Pop `depth` keys and remove that element, or the whole variable when
    /// `depth` is 0 (ARR-3).
    DeleteVar {
        name: String,
        depth: usize,
    },
    /// Pop `count` pairs of key and value (the first pair deepest) and push
    /// an array of them; a key that comes twice keeps the last value (ARR-8).
    MakeArray {
        count: usize,
    },
    /// Pop the selection's operands and an array, and push the element in
    /// that position, or a sequence of the elements in that range (ARR-17).
    ElementOf(SelShape),
    /// Pop the operands, the list (unless `var` names the variable holding
    /// it), and a value; put the value into, before, or after that position
    /// (ARR-17); then push the list, or store it back into `var`.
    PutElement {
        shape: SelShape,
        placement: Placement,
        var: Option<String>,
    },
    /// Pop the operands and the list (unless `var` names it); remove the
    /// elements in that position (ARR-17); push it or store it back.
    DeleteElement {
        shape: SelShape,
        var: Option<String>,
    },
    /// Pop `count` values (the first deepest) and push an array with keys
    /// 1 to `count` (ARR-9).
    MakeList {
        count: usize,
    },
    /// Pop the delimiters (`secondary` on top, if there is one) and a value,
    /// and push the value split into an array (ARR-10).
    Split {
        secondary: bool,
        as_set: bool,
    },
    /// Pop the delimiters and an array, and push its elements joined into
    /// text (ARR-11). A value that is not an array comes back unchanged.
    /// `split ... by row|column` (DLM-2).
    SplitTable {
        column: bool,
    },
    /// `combine ... by row|column` (DLM-2).
    CombineTable {
        column: bool,
    },
    Combine {
        secondary: bool,
    },
    /// Pop the message (if `with_message`), the topics, and the subscriber's
    /// reference (PUB-1); without a message, it unsubscribes.
    Subscribe {
        with_message: bool,
    },
    /// Pop a point and a button's reference, and have the host open the
    /// button's menu there (MNU-30).
    PopupButton,
    /// Pop a value and a topic, and publish it (PUB-3).
    Publish,
    /// Pop a reference to a stack (or a card of one), give that stack a
    /// mode, and push the reference back (WIN-2).
    SetStackMode(String),
    /// Wait until the current stack, opened as modal, closes (WIN-11).
    WaitModal,
    /// Send the stack just opened as a menu xtPlaceMenu (MNU-28).
    PlaceMenu,
    /// Pop a reference to a stack and close its window (WIN-3).
    CloseStack,
    /// A HyperCard menu command (MNU-5 to MNU-9); see `MenuOp` for what it
    /// pops.
    Menu(MenuOp),
    /// `there is a menu ...` (MNU-19): pops the item (if any) and the
    /// menu's name; pushes true or false.
    MenuThere {
        has_item: bool,
        negate: bool,
    },
    /// `menu "Font"` (MNU-20): pops the name, pushes the menu's items.
    MenuText,
    /// Pop a value and push it as JSON text (JSN-5).
    ToJson {
        pretty: bool,
    },
    /// Pop a value and push its keys, one per line (ARR-4).
    Keys,
    /// Pop a value and push how many elements it has (ARR-5).
    ElementCount,
    /// Pop a value and push whether it is an array, or is not (ARR-6).
    IsArray {
        negate: bool,
    },
    /// Pop the target, the arguments, and the message; send it if anything
    /// handles it, and put `handled` or `unhandled` in `it` (DSP-1).
    Dispatch {
        function: bool,
        args: usize,
    },
    /// Pop a stack reference; add it to or remove it from the libraries
    /// (LIB-7).
    PathScript {
        front: bool,
        insert: bool,
    },
    /// `breakpoint` (DBG-3): nothing, unless the debugger is on.
    Breakpoint,
    UsingStack {
        start: bool,
    },
    /// Start or stop putting new parts in a group (EDT-1); with
    /// `has_target`, the group is on the stack.
    EditGroup {
        has_target: bool,
        start: bool,
    },
    /// Set the tool (TL-1).
    Choose(String),
    /// Pops a tool's name, with or without `tool` (TL-2), and chooses it.
    ChooseValue,
    /// Pop a reference; start or stop that player (PRT-11).
    StartStop {
        start: bool,
    },
    /// Pop a path; load or unload that part file (PRT-7).
    UsingFile {
        start: bool,
    },
    /// Pop a path; load or unload that font file (FNT-8).
    UsingFont {
        start: bool,
        globally: bool,
    },
    /// Pop a key; push that entry of a global array property (DRG-1).
    TheKey(String),
    /// Pop the value and the key; set that entry (DRG-1).
    SetTheKey(String),
    /// Pop a key and a reference; push that entry of an array property
    /// (PRP-10).
    GetPropKey(String),
    /// Pop the value, the key, and a reference; set that entry (PRP-10).
    SetPropKey(String),
    /// Pop a path; push whether that file or folder exists (URL-4).
    PathExists {
        folder: bool,
        negate: bool,
    },
    /// Pop a rect and a point; push whether the point is within (OPR-4).
    Within {
        negate: bool,
    },
    /// Pop the haystack and the needle; push whether the needle is one of
    /// the haystack's pieces of this kind (OPR-3).
    Among {
        kind: ChunkKind,
        negate: bool,
    },
    /// Start or end looking for an object without failing (OBJ-20): while
    /// probing, a missing object gives an empty reference.
    Probe(bool),
    /// Pop a reference; push whether it names an object (OBJ-20).
    Exists {
        negate: bool,
    },
    /// Pop a url; push what it holds (URL-1).
    ReadUrl,
    /// Pop the url and the value; write the value there (URL-2).
    WriteUrl {
        append: bool,
    },
    /// Push the time now in a format (DAT-1).
    Now(crate::datetime::Format),
    /// Pop a text; push it as a date in the formats, or unchanged with
    /// `the result` set to `invalid date` (DAT-2).
    Convert(Vec<crate::datetime::Format>),
    /// Pop the new text, the old text, and the text; push the text with
    /// every old replaced, ignoring case (TXT-1).
    Replace,
    /// Pop a text, store its lines or items as a list in `pieces` (TXT-2),
    /// and push what ends the sorted text, which `SortJoin` pops (TXT-10).
    SortSplit {
        kind: ChunkKind,
        pieces: String,
    },
    /// Pop a sort key and add it to the list in `keys`.
    SortKey {
        keys: String,
    },
    /// Push the pieces in `pieces`, sorted (by the list in `keys`, if
    /// given) and joined again.
    SortJoin {
        kind: ChunkKind,
        pieces: String,
        keys: Option<String>,
        descending: bool,
        by: SortType,
    },
    /// Pop a value; push whether it passes a type check (TYP-1).
    IsType {
        check: TypeCheck,
        negate: bool,
    },
    /// Start `repeat for each`: store the keys of the array in `array` as a
    /// list in `keys`, and 0 in `index` (ARR-7).
    EachStart {
        array: String,
        keys: String,
        index: String,
        what: EachWhat,
    },
    /// Next turn of `repeat for each`: put the next key, or its element,
    /// into `var` and push true, or push false when there are no more.
    EachNext {
        array: String,
        keys: String,
        index: String,
        var: String,
        what: EachWhat,
    },
    /// Pop a file path (if there is one) and a stack reference, and ask the
    /// host to save the stack.
    SaveStack {
        has_path: bool,
    },
    /// Pop a file path, ask the host to read the stack in it (unless it is
    /// open already), and push a reference to the stack.
    OpenStack,
}

/// The menu commands as ops. Each pops, in this order from the top: the
/// messages (if any), the item (if any), the menu, then the value (`Put`).
/// `DoMenu` pops the menu (if any), then the item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenuOp {
    Create,
    Delete {
        has_item: bool,
    },
    Put {
        placement: Placement,
        has_item: bool,
        has_messages: bool,
    },
    Enable {
        on: bool,
        has_item: bool,
    },
    DoMenu {
        has_menu: bool,
    },
    /// Pops the item, then the menu; pushes the property (MNU-10).
    GetItem(ItemProp),
    /// Pops the item, the menu, then the value (MNU-10).
    SetItem(ItemProp),
    /// Pops the menu; pushes how many items it has (MNU-11).
    ItemCount,
}

/// How an object is picked, and so which operands it takes from the stack.
#[derive(Debug, Clone, Copy)]
pub enum ObjShape {
    /// A number or a name, decided when the script runs.
    At,
    Id,
    Ordinal(Ordinal),
    Next,
    Prev,
    Recent,
}

/// How a chunk is selected, and so how many operands it takes from the stack.
#[derive(Debug, Clone, Copy)]
pub enum SelShape {
    /// No operands: `first`, `last`, `middle`, `any`.
    Ordinal(Ordinal),
    /// One operand: the index.
    At,
    /// Two operands: the first and last index.
    Range,
}

#[derive(Debug)]
pub struct Handler {
    pub name: String,
    pub params: Vec<String>,
    pub code: Vec<Op>,
    /// The source line of each op, for error messages.
    pub lines: Vec<usize>,
    /// Where each statement begins, in order, for the debugger (DBG-3). A
    /// change of line isn't enough to tell: what ends a handler or a loop
    /// has the line of the statement before it.
    pub starts: Vec<Start>,
    /// A standard library handler (LIB-4): it may call `hostInfo`, and its
    /// line numbers belong to the library, not to the script being run.
    pub trusted: bool,
    /// Declared `private` (HND-19): found only by calls from its own script.
    pub private: bool,
    /// The part definition it belongs to (PRT-5), by lowercase name; `None`
    /// for a handler in an object's script or in loaded source.
    pub part: Option<Rc<str>>,
    /// A property handler declared with its key in brackets (PRP-11).
    pub keyed: bool,
}

/// The variable each argument names, if any (HND-16).
fn arg_refs(args: &[Expr]) -> Option<Rc<[Option<String>]>> {
    let refs: Vec<Option<String>> = args
        .iter()
        .map(|a| match a {
            Expr::Var(v) => Some(v.clone()),
            _ => None,
        })
        .collect();
    refs.iter().any(Option::is_some).then(|| refs.into())
}

pub fn compile_handler(name: &str, params: &[String], body: &[Stmt]) -> Handler {
    let mut c = Compiler {
        code: Vec::new(),
        starts: Vec::new(),
        lines: Vec::new(),
        line: 0,
        loops: Vec::new(),
        switches: Vec::new(),
        next_hidden: 0,
        try_depth: 0,
        variables: Default::default(),
    };
    c.stmts(body);
    c.emit(Op::PushNothing);
    c.emit(Op::Return);
    Handler {
        name: name.to_string(),
        params: params.to_vec(),
        code: c.code,
        lines: c.lines,
        starts: c.starts,
        trusted: false,
        private: false,
        part: None,
        keyed: false,
    }
}

/// Where a statement begins in a handler's code.
#[derive(Debug, Clone, Copy)]
pub struct Start {
    pub at: usize,
    /// `wait until`: it comes back to its beginning to look again, which
    /// doesn't make it run again.
    pub polls: bool,
}

#[derive(Default)]
struct LoopCtx {
    /// Jumps from `exit repeat`, patched to the end of the loop.
    exits: Vec<usize>,
    /// Jumps from `next repeat`, patched to the loop's next-iteration point.
    continues: Vec<usize>,
    /// How many `try` blocks were open when the loop began.
    try_depth: usize,
}

struct Compiler {
    code: Vec<Op>,
    starts: Vec<Start>,
    lines: Vec<usize>,
    line: usize,
    loops: Vec<LoopCtx>,
    /// For each open `switch`: its `break` jumps, and the try depth when
    /// it began.
    switches: Vec<(Vec<usize>, usize)>,
    next_hidden: usize,
    /// How many `try` blocks we are inside right now.
    try_depth: usize,
    /// The variables that lines so far put something into, in lowercase.
    /// From there on such a name is a variable, empty if that line didn't
    /// run, and no longer stands for itself (VAL-20).
    variables: std::collections::HashSet<String>,
}

impl Compiler {
    fn emit(&mut self, op: Op) -> usize {
        match &op {
            Op::Store(name)
            | Op::StoreBefore(name)
            | Op::StoreAfter(name)
            | Op::StoreElement { name, .. }
            | Op::PutChunk { name, .. } => {
                self.variables.insert(name.to_lowercase());
            }
            _ => {}
        }
        self.code.push(op);
        self.lines.push(self.line);
        self.code.len() - 1
    }

    fn here(&self) -> usize {
        self.code.len()
    }

    fn patch(&mut self, at: usize, target: usize) {
        match &mut self.code[at] {
            Op::Jump(t) | Op::JumpIfFalse(t) => *t = target,
            Op::TryBegin { catch_at, .. } => *catch_at = target,
            _ => {}
        }
    }

    /// Evaluate each key once into a hidden variable, so a chunk of an
    /// element can read the element and write it back with the same keys.
    fn store_keys(&mut self, keys: &[Expr]) -> Vec<String> {
        let mut vars = Vec::with_capacity(keys.len());
        for k in keys {
            let var = self.hidden("key");
            self.expr(k);
            self.emit(Op::Store(var.clone()));
            vars.push(var);
        }
        vars
    }

    fn load_element(&mut self, name: &str, key_vars: &[String]) {
        for k in key_vars {
            self.emit(Op::Load(k.clone()));
        }
        self.emit(Op::LoadElement {
            name: name.to_string(),
            depth: key_vars.len(),
        });
    }

    /// Store the value on top of the stack into the element.
    fn store_element(&mut self, name: &str, key_vars: &[String]) {
        for k in key_vars {
            self.emit(Op::Load(k.clone()));
        }
        self.emit(Op::StoreElement {
            name: name.to_string(),
            depth: key_vars.len(),
            placement: Placement::Into,
        });
    }

    /// Work out an expression for each piece of the list in `pieces`, with
    /// the piece in `each`, walking them as `repeat for each` does, and
    /// collect the answers as a list in `answers` (TXT-2, FLT-3).
    fn for_each_piece(&mut self, pieces: &str, expr: &Expr, answers: &str) {
        let order = self.hidden("order");
        let index = self.hidden("index");
        self.emit(Op::EachStart {
            array: pieces.to_string(),
            keys: order.clone(),
            index: index.clone(),
            what: EachWhat::Element,
        });
        let top = self.here();
        self.emit(Op::EachNext {
            array: pieces.to_string(),
            keys: order,
            index,
            var: "each".to_string(),
            what: EachWhat::Element,
        });
        let leave = self.emit(Op::JumpIfFalse(0));
        self.expr(expr);
        self.emit(Op::SortKey {
            keys: answers.to_string(),
        });
        self.emit(Op::Jump(top));
        let end = self.here();
        self.patch(leave, end);
    }

    /// A variable name the lexer can never produce, for loop counters.
    fn hidden(&mut self, what: &str) -> String {
        self.next_hidden += 1;
        format!("#{what}{}", self.next_hidden)
    }

    fn stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.stmt(stmt);
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        self.line = stmt.line;
        let begun = self.code.len();
        // `repeat forever` runs nothing itself: its first statement begins
        // at the same place, and is the one that counts.
        self.forget_starts(begun);
        self.starts.push(Start {
            at: begun,
            polls: matches!(stmt.kind, StmtKind::Wait(_) | StmtKind::WaitWithMessages(_)),
        });
        self.stmt_kind(stmt);
        // One that runs nothing, such as `global`, isn't a place to stop.
        if self.code.len() == begun {
            self.forget_starts(begun);
        }
    }

    fn forget_starts(&mut self, at: usize) {
        while self.starts.last().is_some_and(|s| s.at == at) {
            self.starts.pop();
        }
    }

    fn stmt_kind(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Put { value, target } => {
                self.expr(value);
                match target {
                    None => {
                        self.emit(Op::Message);
                    }
                    Some((placement, target)) => self.put_target(*placement, target),
                }
            }
            StmtKind::Get(e) => {
                self.expr(e);
                self.emit(Op::Store("it".to_string()));
            }
            StmtKind::Eval(e) => {
                self.expr(e);
                self.emit(Op::Message);
            }
            // LOG-1: `log` runs nothing, its values neither, while the
            // logMessage is empty.
            StmtKind::Call { name, args } if name.eq_ignore_ascii_case("log") => {
                self.emit(Op::Logging);
                let over = self.emit(Op::JumpIfFalse(0));
                for a in args {
                    self.expr(a);
                }
                self.emit(Op::Call {
                    name: name.clone(),
                    argc: args.len(),
                    value: false,
                    refs: arg_refs(args),
                });
                let end = self.code.len();
                self.patch(over, end);
            }
            StmtKind::Call { name, args } => {
                for a in args {
                    self.expr(a);
                }
                self.emit(Op::Call {
                    name: name.clone(),
                    argc: args.len(),
                    value: false,
                    refs: arg_refs(args),
                });
            }
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                self.expr(cond);
                let to_else = self.emit(Op::JumpIfFalse(0));
                self.stmts(then_body);
                if else_body.is_empty() {
                    let end = self.here();
                    self.patch(to_else, end);
                } else {
                    let to_end = self.emit(Op::Jump(0));
                    let else_start = self.here();
                    self.patch(to_else, else_start);
                    self.stmts(else_body);
                    let end = self.here();
                    self.patch(to_end, end);
                }
            }
            StmtKind::Repeat { kind, body } => self.repeat(kind, body),
            StmtKind::Wait(WaitKind::For(amount, unit)) => {
                self.expr(amount);
                self.emit(Op::Wait(*unit));
            }
            StmtKind::Wait(WaitKind::Until(cond)) => self.wait_loop(cond, true, false),
            StmtKind::Wait(WaitKind::While(cond)) => self.wait_loop(cond, false, false),
            // CTL-14: a deadline, checked each time the handler comes back
            // to it, since events may run in between.
            StmtKind::WaitWithMessages(WaitKind::For(amount, unit)) => {
                self.expr(amount);
                self.emit(Op::Deadline(*unit));
                self.emit(Op::WaitDeadline);
            }
            StmtKind::WaitWithMessages(WaitKind::Until(cond)) => self.wait_loop(cond, true, true),
            StmtKind::WaitWithMessages(WaitKind::While(cond)) => self.wait_loop(cond, false, true),
            StmtKind::Return(value) => {
                match value {
                    Some(e) => self.expr(e),
                    None => {
                        self.emit(Op::PushNothing);
                    }
                }
                self.emit(Op::Return);
            }
            StmtKind::ReturnFor { value, error } => {
                self.expr(value);
                self.emit(Op::ReturnFor { error: *error });
            }
            StmtKind::Exit(ExitKind::Handler) => {
                self.emit(Op::PushNothing);
                self.emit(Op::Return);
            }
            StmtKind::Exit(ExitKind::ToTop) => {
                self.emit(Op::ExitToTop);
            }
            StmtKind::Exit(ExitKind::Repeat) => {
                self.leave_tries();
                let at = self.emit(Op::Jump(0));
                if let Some(ctx) = self.loops.last_mut() {
                    ctx.exits.push(at);
                }
            }
            StmtKind::Switch { subject, cases } => self.switch(subject.as_ref(), cases),
            StmtKind::Break => {
                // Close the try blocks opened inside the switch, then leave.
                let depth = self.switches.last().map_or(self.try_depth, |s| s.1);
                for _ in depth..self.try_depth {
                    self.emit(Op::TryEnd);
                }
                let at = self.emit(Op::Jump(0));
                if let Some(s) = self.switches.last_mut() {
                    s.0.push(at);
                }
            }
            StmtKind::NextRepeat => {
                self.leave_tries();
                let at = self.emit(Op::Jump(0));
                if let Some(ctx) = self.loops.last_mut() {
                    ctx.continues.push(at);
                }
            }
            StmtKind::Global(names) => {
                for name in names {
                    self.emit(Op::Global(name.clone()));
                }
            }
            StmtKind::Local(names) => {
                for (name, init) in names {
                    match init {
                        Some(e) => self.expr(e),
                        None => {
                            self.emit(Op::PushNothing);
                        }
                    }
                    self.emit(Op::Local(name.clone()));
                }
            }
            StmtKind::Set { prop, value } => {
                self.expr(value);
                self.emit(Op::SetProp(prop.clone()));
            }
            StmtKind::Delete(Target::Position { sel, of }) => {
                self.change_position(sel, of, |shape, var| Op::DeleteElement { shape, var });
            }
            StmtKind::Delete(target) => self.delete_target(target),
            StmtKind::DeleteVar(target) => {
                let (name, keys): (String, &[Expr]) = match target {
                    Target::Var(n) => (n.clone(), &[]),
                    Target::Element { var, keys } => (var.clone(), keys),
                    // The parser only allows a variable or an element here.
                    _ => return,
                };
                for k in keys {
                    self.expr(k);
                }
                self.emit(Op::DeleteVar {
                    name,
                    depth: keys.len(),
                });
            }
            StmtKind::SetChunkProp {
                prop,
                target,
                value,
            } => {
                self.expr(value);
                let (base, steps) = flatten_target(target);
                if let Base::Object(spec) = base {
                    self.obj_spec(spec);
                }
                let steps = self.chunk_operands(&steps);
                self.emit(Op::SetChunkProp {
                    name: prop.clone(),
                    steps,
                });
            }
            StmtKind::SetSelectionProp { prop, value } => {
                self.expr(value);
                self.emit(Op::SetChunkProp {
                    name: prop.clone(),
                    steps: Vec::new(),
                });
            }
            StmtKind::Print { what, from, into } => {
                // Always three values under what is printed: its corners,
                // and where it goes; empty for none.
                let (start, end) = match from {
                    Some((start, end)) => (Some(start), Some(end)),
                    None => (None, None),
                };
                for given in [start, end, into.as_ref()] {
                    match given {
                        Some(e) => self.expr(e),
                        None => {
                            self.emit(Op::Push(String::new()));
                        }
                    }
                }
                let printed = match what {
                    PrintWhat::Object(o) => {
                        self.obj_spec(o);
                        Op::Print(Printed::Object)
                    }
                    PrintWhat::Cards { marked } => Op::Print(Printed::Cards(*marked)),
                    PrintWhat::Count(n) => {
                        self.expr(n);
                        Op::Print(Printed::Count)
                    }
                };
                self.emit(printed);
            }
            StmtKind::PrintToPdf { file, options } => {
                self.expr(file);
                match options {
                    Some(e) => self.expr(e),
                    None => {
                        self.emit(Op::Push(String::new()));
                    }
                }
                self.emit(Op::PrintToPdf);
            }
            StmtKind::Printing(verb) => {
                self.emit(Op::Printing(*verb));
            }
            StmtKind::MarkAll(on) => {
                self.emit(Op::MarkAll(*on));
            }
            StmtKind::MarkWhere(on, condition) => {
                self.emit(Op::MarkStart);
                let top = self.here();
                self.emit(Op::MarkNext);
                let leave = self.emit(Op::JumpIfFalse(0));
                self.expr(condition);
                self.emit(Op::JumpIfFalse(top));
                self.emit(Op::MarkThis(*on));
                self.emit(Op::Jump(top));
                let end = self.here();
                self.patch(leave, end);
            }
            StmtKind::MarkFinding {
                on,
                mode,
                text,
                field,
            } => {
                self.expr(text);
                if let Some(f) = field {
                    self.obj_spec(f);
                }
                self.emit(Op::MarkFinding {
                    on: *on,
                    mode: *mode,
                    in_field: field.is_some(),
                });
            }
            StmtKind::SetObjProp {
                prop,
                target,
                value,
            } => {
                self.expr(value);
                self.obj_spec(target);
                self.emit(Op::SetObjProp(prop.clone()));
                // Setting a stack's currentCard goes there (OBJ-41): the
                // setter leaves the messages `go` sends, maybe none.
                if prop.eq_ignore_ascii_case("currentcard") {
                    self.emit(Op::SendOpening);
                }
            }
            StmtKind::ResetTemplate(kind) => {
                self.emit(Op::ResetTemplate(*kind));
            }
            StmtKind::Create {
                invisible,
                kind,
                name,
                parent,
                part,
                as_kind,
            } => {
                if let Some(n) = name {
                    self.expr(n);
                }
                if let Some(p) = parent {
                    self.obj_spec(p);
                }
                if let Some(k) = as_kind {
                    self.expr(k);
                }
                self.emit(Op::CreateObj {
                    kind: *kind,
                    has_name: name.is_some(),
                    has_parent: parent.is_some(),
                    part: part.clone(),
                    widget: as_kind.is_some(),
                });
                if *invisible {
                    self.emit(Op::Push("false".to_string()));
                    self.emit(Op::Load("it".to_string()));
                    self.emit(Op::SetObjProp("visible".to_string()));
                }
            }
            StmtKind::SetTheKey { prop, key, value } => {
                self.expr(value);
                self.expr(key);
                self.emit(Op::SetTheKey(prop.clone()));
            }
            StmtKind::SetPropKey {
                prop,
                key,
                target,
                value,
            } => {
                self.expr(value);
                self.expr(key);
                self.obj_spec(target);
                self.emit(Op::SetPropKey(prop.clone()));
            }
            StmtKind::Dispatch {
                function,
                message,
                target,
                args,
            } => {
                self.expr(message);
                for a in args {
                    self.expr(a);
                }
                // No `to`: `me`, or the current card outside an object's
                // script (an empty reference, resolved when it runs).
                match target {
                    Some(t) => self.obj_spec(t),
                    None => {
                        self.emit(Op::Push(String::new()));
                    }
                }
                self.emit(Op::Dispatch {
                    function: *function,
                    args: args.len(),
                });
            }
            StmtKind::Relayer {
                control,
                place,
                target,
            } => {
                self.obj_spec(control);
                let layer = match target {
                    LayerTarget::Object(spec) => {
                        self.obj_spec(spec);
                        false
                    }
                    LayerTarget::Layer(number) => {
                        self.expr(number);
                        true
                    }
                };
                self.emit(Op::Relayer {
                    place: *place,
                    layer,
                });
            }
            StmtKind::PlaceGroup(group, card, on) => {
                self.obj_spec(group);
                self.obj_spec(card);
                self.emit(Op::PlaceGroup { on: *on });
            }
            StmtKind::DeleteObj(spec) => {
                self.obj_spec(spec);
                self.emit(Op::DeleteObj);
            }
            StmtKind::SaveStack { target, path } => {
                self.obj_spec(target);
                if let Some(p) = path {
                    self.expr(p);
                }
                self.emit(Op::SaveStack {
                    has_path: path.is_some(),
                });
            }
            StmtKind::OpenStack(path) => {
                // Opening a stack goes to it, like `go stack`.
                self.expr(path);
                self.emit(Op::OpenStack);
                self.emit(Op::GoTo);
                self.emit(Op::SendOpening);
            }
            StmtKind::Menu(cmd) => {
                let op = match cmd {
                    MenuCmd::Create(menu) => {
                        self.expr(menu);
                        MenuOp::Create
                    }
                    MenuCmd::Delete { item, menu } => {
                        self.expr(menu);
                        if let Some(i) = item {
                            self.expr(i);
                        }
                        MenuOp::Delete {
                            has_item: item.is_some(),
                        }
                    }
                    MenuCmd::Put {
                        value,
                        placement,
                        item,
                        menu,
                        messages,
                    } => {
                        self.expr(value);
                        self.expr(menu);
                        if let Some(i) = item {
                            self.expr(i);
                        }
                        if let Some(m) = messages {
                            self.expr(m);
                        }
                        MenuOp::Put {
                            placement: *placement,
                            has_item: item.is_some(),
                            has_messages: messages.is_some(),
                        }
                    }
                    MenuCmd::Enable { on, item, menu } => {
                        self.expr(menu);
                        if let Some(i) = item {
                            self.expr(i);
                        }
                        MenuOp::Enable {
                            on: *on,
                            has_item: item.is_some(),
                        }
                    }
                    MenuCmd::SetItem {
                        prop,
                        item,
                        menu,
                        value,
                    } => {
                        self.expr(value);
                        self.expr(menu);
                        self.expr(item);
                        MenuOp::SetItem(*prop)
                    }
                    MenuCmd::DoMenu { item, menu } => {
                        self.expr(item);
                        if let Some(m) = menu {
                            self.expr(m);
                        }
                        MenuOp::DoMenu {
                            has_menu: menu.is_some(),
                        }
                    }
                };
                self.emit(Op::Menu(op));
            }
            StmtKind::Subscribe {
                who,
                topics,
                message,
            } => {
                self.obj_spec(who);
                self.expr(topics);
                if let Some(message) = message {
                    self.expr(message);
                }
                self.emit(Op::Subscribe {
                    with_message: message.is_some(),
                });
            }
            StmtKind::PopupButton { button, at } => {
                self.obj_spec(button);
                self.expr(at);
                self.emit(Op::PopupButton);
            }
            StmtKind::Publish { topic, value } => {
                self.expr(topic);
                self.expr(value);
                self.emit(Op::Publish);
            }
            StmtKind::Breakpoint => {
                self.emit(Op::Breakpoint);
            }
            StmtKind::ClearSelected => {
                self.emit(Op::ClearSelected);
            }
            StmtKind::Compact(stack) => {
                self.obj_spec(stack);
                self.emit(Op::Compact);
            }
            StmtKind::Revert(stack) => {
                // RVT-1: read the file first, so a file that can't be read
                // changes nothing (RevertRead then skips the rest); close
                // the stack, with its messages; put the file's in its
                // place; and open that.
                self.obj_spec(stack);
                self.emit(Op::RevertRead);
                self.emit(Op::CloseStack);
                self.emit(Op::RevertSwap);
                self.emit(Op::GoTo);
                self.emit(Op::SendOpening);
            }
            StmtKind::Seek {
                offset,
                relative,
                file,
            } => {
                self.expr(offset);
                self.expr(file);
                self.emit(Op::Seek {
                    relative: *relative,
                });
            }
            StmtKind::StackMode { target, mode } => {
                // Set the mode, then open it as `go` does.
                self.obj_spec(target);
                self.emit(Op::SetStackMode(mode.clone()));
                self.emit(Op::GoTo);
                self.emit(Op::SendOpening);
                // A menu goes to its place once its stack has had its opening
                // messages, which may change its size (MNU-28).
                if crate::objects::is_menu_mode(mode) {
                    self.emit(Op::PlaceMenu);
                }
                if mode == "modal" || crate::objects::is_menu_mode(mode) {
                    self.emit(Op::WaitModal);
                }
            }
            StmtKind::CloseStack(target) => {
                self.obj_spec(target);
                self.emit(Op::CloseStack);
            }
            StmtKind::VisualEffect(effect) => {
                self.effect(effect, false);
            }
            StmtKind::GoHistory(step, count, effect) => {
                if let Some(e) = effect {
                    self.effect(e, false);
                }
                match count {
                    Some(count) => self.expr(count),
                    None => {
                        self.emit(Op::Push("1".into()));
                    }
                }
                self.emit(Op::GoHistory(*step));
                self.emit(Op::SendOpening);
            }
            StmtKind::Go(spec, effect) => {
                if let Some(e) = effect {
                    self.effect(e, false);
                }
                self.obj_spec(spec);
                self.emit(Op::GoTo);
                self.emit(Op::SendOpening);
            }
            StmtKind::Send {
                message,
                target,
                delay,
            } => {
                self.expr(message);
                self.obj_spec(target);
                match delay {
                    None => {
                        self.emit(Op::Send);
                    }
                    Some((amount, unit)) => {
                        self.expr(amount);
                        self.emit(Op::SendLater(*unit));
                    }
                }
            }
            StmtKind::CallHandler { message, target } => {
                self.expr(message);
                match target {
                    Some(spec) => self.obj_spec(spec),
                    None => {
                        self.emit(Op::Push(String::new()));
                    }
                }
                self.emit(Op::CallHandler);
            }
            StmtKind::Group(objects) => {
                for object in objects {
                    self.obj_spec(object);
                }
                self.emit(Op::Group(objects.len()));
            }
            StmtKind::Ungroup(group) => {
                if let Some(g) = group {
                    self.obj_spec(g);
                }
                self.emit(Op::Ungroup {
                    given: group.is_some(),
                });
            }
            StmtKind::CloneObj {
                object,
                invisible,
                name,
            } => {
                self.obj_spec(object);
                if let Some(n) = name {
                    self.expr(n);
                }
                self.emit(Op::CloneObj {
                    invisible: *invisible,
                    named: name.is_some(),
                });
                self.emit(Op::SendOpening);
            }
            StmtKind::CopyObj { objects, to, cut } => {
                for spec in objects.iter().chain(to) {
                    self.obj_spec(spec);
                }
                self.emit(Op::CopyObj {
                    count: objects.len(),
                    to: to.is_some(),
                    cut: *cut,
                });
            }
            StmtKind::Paste => {
                self.emit(Op::Paste);
                self.emit(Op::SendOpening);
            }
            StmtKind::SelectObjects(objects) => {
                for object in objects {
                    self.obj_spec(object);
                }
                self.emit(Op::SelectObjects(objects.len()));
            }
            StmtKind::SelectChunk { target, point } => {
                let (base, steps) = flatten_target(target);
                if let Base::Object(spec) = base {
                    self.obj_spec(spec);
                }
                let steps = self.chunk_operands(&steps);
                self.emit(Op::SelectChunk {
                    steps,
                    point: *point,
                });
            }
            StmtKind::Select(what) => match what {
                None => {
                    self.emit(Op::Select(None));
                }
                Some(w) => {
                    let (kind, has_to) = match &w.chunk {
                        Some((kind, from, to)) => {
                            self.expr(from);
                            if let Some(t) = to {
                                self.expr(t);
                            }
                            (Some(*kind), to.is_some())
                        }
                        None => (None, false),
                    };
                    self.obj_spec(&w.field);
                    self.emit(Op::Select(Some((kind, has_to, w.point))));
                }
            },
            StmtKind::Nothing => {}
            StmtKind::Seq(stmts) => self.stmts(stmts),
            StmtKind::Socket(cmd) => {
                let (kind, until, count, message) = match cmd {
                    SocketStmt::Open {
                        to,
                        from,
                        datagram,
                        secure,
                        message,
                    } => {
                        self.expr(to);
                        match from {
                            Some(from) => self.expr(from),
                            None => {
                                self.emit(Op::Push(String::new()));
                            }
                        }
                        let secure = secure.as_deref().map(|how| self.secure(how));
                        let open = SocketOp::Open {
                            datagram: *datagram,
                            secure,
                        };
                        (open, None, None, message)
                    }
                    SocketStmt::Secure { socket, how } => {
                        self.expr(socket);
                        let verify = self.secure(how);
                        (SocketOp::Secure { verify }, None, None, &None)
                    }
                    SocketStmt::Close { socket } => {
                        self.expr(socket);
                        (SocketOp::Close, None, None, &None)
                    }
                    SocketStmt::Write {
                        data,
                        socket,
                        message,
                    } => {
                        self.expr(data);
                        self.expr(socket);
                        (SocketOp::Write, None, None, message)
                    }
                    SocketStmt::Read {
                        socket,
                        until,
                        count,
                        message,
                    } => {
                        self.expr(socket);
                        (SocketOp::Read, until.as_ref(), count.as_ref(), message)
                    }
                    SocketStmt::Accept {
                        port,
                        datagram,
                        secure,
                        message,
                    } => {
                        self.expr(port);
                        let secure = secure.as_deref().map(|how| self.secure(how));
                        self.expr(message);
                        let accept = SocketOp::Accept {
                            datagram: *datagram,
                            secure,
                        };
                        (accept, None, None, &None)
                    }
                };
                if let Some(u) = until {
                    self.expr(u);
                }
                if let Some(c) = count {
                    self.expr(c);
                }
                if let Some(m) = message {
                    self.expr(m);
                }
                let accepts = matches!(kind, SocketOp::Accept { .. });
                let reads_now = kind == SocketOp::Read && message.is_none();
                self.emit(Op::Socket {
                    kind,
                    has_until: until.is_some(),
                    has_count: count.is_some(),
                    has_message: message.is_some() || accepts,
                });
                // A read that waits for its data puts it in `it`, and accept
                // the port it got.
                if reads_now || accepts {
                    self.emit(Op::Store("it".to_string()));
                }
            }
            StmtKind::Stream(cmd) => self.stream(cmd),
            StmtKind::CreateFolder(path) => {
                self.expr(path);
                self.emit(Op::CreateFolder);
            }
            StmtKind::RenamePath { from, to } => {
                self.expr(from);
                self.expr(to);
                self.emit(Op::RenamePath);
            }
            StmtKind::PostUrl { data, url } => {
                self.expr(data);
                self.expr(url);
                self.emit(Op::PostUrl);
                self.emit(Op::Store("it".to_string()));
            }
            StmtKind::DeleteUrl(url) => {
                self.expr(url);
                self.emit(Op::DeleteUrl);
            }
            StmtKind::DeletePath { path, folder } => {
                self.expr(path);
                self.emit(Op::DeletePath { folder: *folder });
            }
            StmtKind::PutSelection { value, placement } => {
                self.expr(value);
                self.emit(Op::PutSelection(*placement));
            }
            StmtKind::Focus(None) => {
                self.emit(Op::Select(None));
            }
            StmtKind::Focus(Some(spec)) => {
                self.obj_spec(spec);
                self.emit(Op::Focus);
            }
            StmtKind::Grab(spec) => {
                self.obj_spec(spec);
                self.emit(Op::Grab);
            }
            StmtKind::Find { mode, text, field } => {
                self.expr(text);
                if let Some(f) = field {
                    self.obj_spec(f);
                }
                self.emit(Op::Find {
                    mode: *mode,
                    in_field: field.is_some(),
                });
                self.emit(Op::SendOpening);
            }
            StmtKind::PathScript {
                target,
                front,
                insert,
            } => {
                self.obj_spec(target);
                self.emit(Op::PathScript {
                    front: *front,
                    insert: *insert,
                });
            }
            StmtKind::UsingStack { target, start } => {
                self.obj_spec(target);
                self.emit(Op::UsingStack { start: *start });
            }
            StmtKind::EditGroup { target, start } => {
                if let Some(target) = target {
                    self.obj_spec(target);
                }
                self.emit(Op::EditGroup {
                    has_target: target.is_some(),
                    start: *start,
                });
            }
            StmtKind::ChooseValue(name) => {
                self.expr(name);
                self.emit(Op::ChooseValue);
            }
            StmtKind::Choose(tool) => {
                self.emit(Op::Choose(tool.clone()));
            }
            StmtKind::StartStop { target, start } => {
                self.obj_spec(target);
                self.emit(Op::StartStop { start: *start });
            }
            StmtKind::UsingFile { path, start } => {
                self.expr(path);
                self.emit(Op::UsingFile { start: *start });
            }
            StmtKind::UsingFont {
                path,
                start,
                globally,
            } => {
                self.expr(path);
                self.emit(Op::UsingFont {
                    start: *start,
                    globally: *globally,
                });
            }
            StmtKind::PutUrl { value, url, append } => {
                self.expr(value);
                self.expr(url);
                self.emit(Op::WriteUrl { append: *append });
            }
            StmtKind::Play(PlayStmt::Stop) => {
                self.emit(Op::PlayStop);
            }
            StmtKind::Play(PlayStmt::Sound {
                kind,
                what,
                looping,
                tempo,
                notes,
            }) => {
                self.expr(what);
                if let Some(t) = tempo {
                    self.expr(t);
                }
                if let Some(n) = notes {
                    self.expr(n);
                }
                self.emit(Op::Play {
                    kind: *kind,
                    looping: *looping,
                    has_tempo: tempo.is_some(),
                    has_notes: notes.is_some(),
                });
            }
            StmtKind::Warn(message) => {
                self.emit(Op::Warn(message.clone()));
            }
            StmtKind::ClickAt { loc, keys } => {
                self.expr(loc);
                self.emit(Op::ClickAt(keys.clone()));
            }
            StmtKind::Drag { from, to, keys } => {
                self.expr(from);
                self.expr(to);
                self.emit(Op::Drag(keys.clone()));
            }
            StmtKind::Quit(code) => {
                if let Some(c) = code {
                    self.expr(c);
                }
                self.emit(Op::Quit(code.is_some()));
            }
            StmtKind::Beep(times) => {
                if let Some(t) = times {
                    self.expr(t);
                }
                self.emit(Op::Beep(times.is_some()));
            }
            StmtKind::Lock { what, on } => {
                self.emit(Op::Lock(what.clone(), *on));
            }
            StmtKind::LockScreenFor(target) => {
                self.obj_spec(target);
                self.emit(Op::LockScreenFor);
            }
            StmtKind::LockScreenIn(rect) => {
                self.expr(rect);
                self.emit(Op::LockScreenIn);
            }
            StmtKind::LockScreen(on, effect) => {
                self.emit(Op::LockScreen(*on));
                if let Some(e) = effect {
                    self.effect(e, true);
                }
            }
            StmtKind::Cancel(id) => {
                self.expr(id);
                self.emit(Op::Cancel);
            }
            StmtKind::Pass(name) => {
                self.emit(Op::Pass(name.clone()));
            }
            StmtKind::Try {
                body,
                var,
                catch_body,
                finally_body,
            } => {
                let begin = self.emit(Op::TryBegin {
                    catch_at: 0,
                    var: var.clone().unwrap_or_default(),
                });
                self.try_depth += 1;
                self.stmts(body);
                self.try_depth -= 1;
                self.emit(Op::TryEnd);
                let skip = self.emit(Op::Jump(0));
                let catch_start = self.here();
                self.patch(begin, catch_start);
                self.stmts(catch_body);
                let end = self.here();
                self.patch(skip, end);
                // Provisional (CTL-14): `finally` runs when the body or the
                // catch ends normally; `exit`, `return`, or an error out of
                // the catch skip it.
                self.stmts(finally_body);
            }
            StmtKind::Do { script, language } => {
                self.expr(script);
                self.emit(Op::DoShell {
                    shell: language.clone(),
                });
            }
            StmtKind::DoJavaScript { script, target } => {
                self.expr(script);
                if let Some(t) = target {
                    self.obj_spec(t);
                }
                self.emit(Op::DoJavaScript {
                    in_object: target.is_some(),
                });
            }
            StmtKind::DebugDo(script) => {
                self.expr(script);
                self.emit(Op::DebugDo);
            }
            StmtKind::DoScript(script) => {
                self.expr(script);
                self.emit(Op::DoScript);
            }
            StmtKind::Throw(e) => {
                self.expr(e);
                self.emit(Op::Throw);
            }
            StmtKind::Answer {
                icon,
                prompt,
                buttons,
            } => {
                self.expr(prompt);
                for b in buttons {
                    self.expr(b);
                }
                if let Some(icon) = icon {
                    self.emit(Op::DialogIcon(*icon));
                }
                self.emit(Op::Answer {
                    buttons: buttons.len(),
                });
            }
            StmtKind::Pick {
                multiple,
                prompt,
                list,
                buttons,
                at,
            } => {
                self.expr(prompt);
                self.expr(list);
                for b in buttons {
                    self.expr(b);
                }
                if let Some(at) = at {
                    self.expr(at);
                }
                self.emit(Op::Pick {
                    multiple: *multiple,
                    buttons: buttons.len(),
                    has_at: at.is_some(),
                });
            }
            StmtKind::Dialog {
                form,
                prompt,
                default,
                types,
            } => {
                if let Some(p) = prompt {
                    self.expr(p);
                }
                if let Some(d) = default {
                    self.expr(d);
                }
                for t in types {
                    self.expr(t);
                }
                self.emit(Op::Dialog {
                    form: *form,
                    has_prompt: prompt.is_some(),
                    has_default: default.is_some(),
                    types: types.len(),
                });
            }
            StmtKind::Ask {
                icon,
                prompt,
                default,
            } => {
                self.expr(prompt);
                if let Some(d) = default {
                    self.expr(d);
                }
                if let Some(icon) = icon {
                    self.emit(Op::DialogIcon(*icon));
                }
                self.emit(Op::Ask {
                    has_default: default.is_some(),
                });
            }
        }
    }

    /// Emit the operand expressions of each chunk step, innermost first, and
    /// return the shape of each step.
    /// Push a selection's operands, and say what they are.
    fn selection(&mut self, sel: &ChunkSel) -> SelShape {
        match sel {
            ChunkSel::Ordinal(o) => SelShape::Ordinal(*o),
            ChunkSel::At(e) => {
                self.expr(e);
                SelShape::At
            }
            ChunkSel::Range(a, b) => {
                self.expr(a);
                self.expr(b);
                SelShape::Range
            }
        }
    }

    /// Change an element of a list by position (ARR-17): read the list (a
    /// variable, or an element of an array variable), push the selection,
    /// run `op`, and store the list back. A value to put, if any, is
    /// already on the stack.
    fn change_position(
        &mut self,
        sel: &ChunkSel,
        of: &Target,
        op: impl FnOnce(SelShape, Option<String>) -> Op,
    ) {
        match of {
            Target::Element { var, keys } => {
                let key_vars = self.store_keys(keys);
                self.load_element(var, &key_vars);
                let shape = self.selection(sel);
                self.emit(op(shape, None));
                self.store_element(var, &key_vars);
            }
            // A variable's list is changed where it is, not copied.
            Target::Var(name) => {
                let shape = self.selection(sel);
                self.emit(op(shape, Some(name.clone())));
            }
            // The parser makes `of` a variable or an element only.
            Target::Object(_) | Target::Chunk { .. } | Target::Position { .. } => {}
        }
    }

    fn chunk_operands(&mut self, steps: &[(ChunkKind, &ChunkSel)]) -> Vec<(ChunkKind, SelShape)> {
        let mut shapes = Vec::new();
        for (kind, sel) in steps {
            match sel {
                ChunkSel::Ordinal(o) => shapes.push((*kind, SelShape::Ordinal(*o))),
                ChunkSel::At(e) => {
                    self.expr(e);
                    shapes.push((*kind, SelShape::At));
                }
                ChunkSel::Range(a, b) => {
                    self.expr(a);
                    self.expr(b);
                    shapes.push((*kind, SelShape::Range));
                }
            }
        }
        shapes
    }

    /// Delete a chunk of a variable, an element, or a field. A chunk of an
    /// element by position (ARR-18) is deleted from a copy of the element,
    /// which is put back.
    fn delete_target(&mut self, target: &Target) {
        if let Some((position, on_copy, text_var)) = self.chunk_of_position(target) {
            self.delete_target(&on_copy);
            self.emit(Op::Load(text_var));
            self.put_target(Placement::Into, position);
            return;
        }
        let (base, steps) = flatten_target(target);
        match base {
            Base::Var(name) => {
                let shapes = self.chunk_operands(&steps);
                self.emit(Op::DeleteChunk {
                    name,
                    steps: shapes,
                });
            }
            Base::Element(name, keys) => {
                // Read the element's text, delete from it, and write it back.
                let key_vars = self.store_keys(keys);
                let text_var = self.hidden("text");
                self.load_element(&name, &key_vars);
                self.emit(Op::Store(text_var.clone()));
                let shapes = self.chunk_operands(&steps);
                self.emit(Op::DeleteChunk {
                    name: text_var.clone(),
                    steps: shapes,
                });
                self.emit(Op::Load(text_var));
                self.store_element(&name, &key_vars);
            }
            Base::Object(spec) => {
                // Read the field's text, delete from it, and write it back.
                let ref_var = self.hidden("ref");
                let text_var = self.hidden("text");
                self.obj_spec(spec);
                self.emit(Op::Store(ref_var.clone()));
                self.emit(Op::Load(ref_var.clone()));
                self.emit(Op::ObjText);
                self.emit(Op::Store(text_var.clone()));
                let shapes = self.chunk_operands(&steps);
                self.emit(Op::DeleteChunk {
                    name: text_var.clone(),
                    steps: shapes,
                });
                self.emit(Op::Load(text_var));
                self.emit(Op::Load(ref_var));
                self.emit(Op::PutObject(Placement::Into));
            }
        }
    }

    /// ARR-18: a chunk of an element by position, as `char 2 of element 3 of
    /// tList`: the element is read into a hidden variable, and the same
    /// chunks of that variable are given back, with the position and the
    /// variable, for the caller to change it and put it back.
    fn chunk_of_position<'t>(
        &mut self,
        target: &'t Target,
    ) -> Option<(&'t Target, Target, String)> {
        let mut steps = Vec::new();
        let mut current = target;
        let position = loop {
            match current {
                Target::Chunk { kind, sel, of } => {
                    steps.push((*kind, sel.clone()));
                    current = &**of;
                }
                Target::Position { .. } if !steps.is_empty() => break current,
                _ => return None,
            }
        };
        let text_var = self.hidden("element");
        self.expr(&position_expr(position));
        self.emit(Op::Store(text_var.clone()));
        let mut on_copy = Target::Var(text_var.clone());
        for (kind, sel) in steps.into_iter().rev() {
            on_copy = Target::Chunk {
                kind,
                sel,
                of: Box::new(on_copy),
            };
        }
        Some((position, on_copy, text_var))
    }

    /// Store the value on top of the stack into a variable, a field, or a
    /// chunk of one of them.
    fn put_target(&mut self, placement: Placement, target: &Target) {
        if let Target::Position { sel, of } = target {
            self.change_position(sel, of, |shape, var| Op::PutElement {
                shape,
                placement,
                var,
            });
            return;
        }
        // ARR-18: the value goes into a chunk of a copy of the element,
        // which is put back.
        if is_chunk_of_position(target) {
            let value_var = self.hidden("value");
            self.emit(Op::Store(value_var.clone()));
            if let Some((position, on_copy, text_var)) = self.chunk_of_position(target) {
                self.emit(Op::Load(value_var));
                self.put_target(placement, &on_copy);
                self.emit(Op::Load(text_var));
                self.put_target(Placement::Into, position);
            }
            return;
        }
        let (base, steps) = flatten_target(target);
        match base {
            Base::Var(name) => {
                if steps.is_empty() {
                    match placement {
                        Placement::Into => self.emit(Op::Store(name)),
                        Placement::Before => self.emit(Op::StoreBefore(name)),
                        Placement::After => self.emit(Op::StoreAfter(name)),
                    };
                    return;
                }
                let shapes = self.chunk_operands(&steps);
                self.emit(Op::PutChunk {
                    name,
                    steps: shapes,
                    placement,
                });
            }
            Base::Element(name, keys) => {
                if steps.is_empty() {
                    for k in keys {
                        self.expr(k);
                    }
                    self.emit(Op::StoreElement {
                        name,
                        depth: keys.len(),
                        placement,
                    });
                    return;
                }
                // A chunk of an element: read the element's text, put into a
                // chunk of it, and write it back, as for a field.
                let key_vars = self.store_keys(keys);
                let text_var = self.hidden("text");
                self.load_element(&name, &key_vars);
                self.emit(Op::Store(text_var.clone()));
                let shapes = self.chunk_operands(&steps);
                self.emit(Op::PutChunk {
                    name: text_var.clone(),
                    steps: shapes,
                    placement,
                });
                self.emit(Op::Load(text_var));
                self.store_element(&name, &key_vars);
            }
            Base::Object(spec) => {
                if steps.is_empty() {
                    self.obj_spec(spec);
                    self.emit(Op::PutObject(placement));
                    return;
                }
                // Read the field's text, put into a chunk of it, and write it back.
                let ref_var = self.hidden("ref");
                let text_var = self.hidden("text");
                self.obj_spec(spec);
                self.emit(Op::Store(ref_var.clone()));
                self.emit(Op::Load(ref_var.clone()));
                self.emit(Op::ObjText);
                self.emit(Op::Store(text_var.clone()));
                let shapes = self.chunk_operands(&steps);
                self.emit(Op::PutChunk {
                    name: text_var.clone(),
                    steps: shapes,
                    placement,
                });
                self.emit(Op::Load(text_var));
                self.emit(Op::Load(ref_var));
                self.emit(Op::PutObject(Placement::Into));
            }
        }
    }

    /// Play a visual effect `now`, or queue it for the next card change.
    fn effect(&mut self, effect: &Effect, now: bool) {
        match effect {
            Effect::Fixed(e) if now => self.emit(Op::ShowEffect(e.clone())),
            Effect::Fixed(e) => self.emit(Op::VisualEffect(e.clone())),
            Effect::Computed(name, words) => {
                self.expr(name);
                let words = words.clone();
                self.emit(Op::ComputedEffect { words, now })
            }
        };
    }

    /// Push the reference to the object a script means.
    fn obj_spec(&mut self, spec: &ObjSpec) {
        match spec {
            ObjSpec::Me => {
                self.emit(Op::MeRef);
            }
            ObjSpec::Target => {
                self.emit(Op::TargetRef);
            }
            ObjSpec::RangeField(selected) => {
                self.emit(Op::RangeFieldRef(*selected));
            }
            ObjSpec::Template(kind) => {
                self.emit(Op::TemplateRef(*kind));
            }
            ObjSpec::This(kind, None) => {
                self.emit(Op::ThisRef(*kind));
            }
            ObjSpec::This(kind, Some(of)) => {
                self.obj_spec(of);
                self.emit(Op::ThisOfRef(*kind));
            }
            ObjSpec::Find {
                kind,
                sel,
                of,
                part,
                layer,
            } => {
                if let Some(container) = of {
                    self.obj_spec(container);
                }
                let shape = match sel {
                    ObjSel::At(e) => {
                        self.expr(e);
                        ObjShape::At
                    }
                    ObjSel::Id(e) => {
                        self.expr(e);
                        ObjShape::Id
                    }
                    ObjSel::Ordinal(o) => ObjShape::Ordinal(*o),
                    ObjSel::Next => ObjShape::Next,
                    ObjSel::Prev => ObjShape::Prev,
                    ObjSel::Recent => ObjShape::Recent,
                };
                self.emit(Op::FindObj {
                    kind: *kind,
                    shape,
                    has_of: of.is_some(),
                    part: part.clone(),
                    layer: *layer,
                });
            }
            // SYN-7: `the long id of the owner of me` finds the owner
            // itself, not by its abbreviated name, which would be looked
            // for in the default stack.
            ObjSpec::Value(e) => match &**e {
                Expr::Prop { name, of } if name == "owner" => self.expr(&Expr::Prop {
                    name: OWNER_REF.to_string(),
                    of: of.clone(),
                }),
                _ => self.expr(e),
            },
        }
    }

    /// `switch` (CTL-9): first the tests, in order, each jumping to its
    /// case's statements; then all the statements one after another, so a
    /// case without `break` falls through into the next.
    fn switch(&mut self, subject: Option<&Expr>, cases: &[(Option<Expr>, Vec<Stmt>)]) {
        let held = self.hidden("switch");
        if let Some(s) = subject {
            self.expr(s);
            self.emit(Op::Store(held.clone()));
        }
        let mut to_body = Vec::with_capacity(cases.len());
        for (value, _) in cases {
            let Some(value) = value else {
                to_body.push(None);
                continue;
            };
            if subject.is_some() {
                self.emit(Op::Load(held.clone()));
                self.expr(value);
                self.emit(Op::Bin(BinOp::Eq));
            } else {
                self.expr(value);
            }
            let skip = self.emit(Op::JumpIfFalse(0));
            to_body.push(Some(self.emit(Op::Jump(0))));
            let next = self.here();
            self.patch(skip, next);
        }
        // No case matched: the default, or past the end.
        let no_match = self.emit(Op::Jump(0));
        self.switches.push((Vec::new(), self.try_depth));
        let mut default_at = None;
        for (i, (_, body)) in cases.iter().enumerate() {
            let start = self.here();
            match to_body[i] {
                Some(jump) => self.patch(jump, start),
                None => default_at = Some(start),
            }
            self.stmts(body);
        }
        let end = self.here();
        self.patch(no_match, default_at.unwrap_or(end));
        let (breaks, _) = self.switches.pop().unwrap_or_default();
        for at in breaks {
            self.patch(at, end);
        }
    }

    /// Before jumping out of a loop, close the `try` blocks opened inside it.
    fn leave_tries(&mut self) {
        let loop_depth = self.loops.last().map_or(0, |ctx| ctx.try_depth);
        for _ in loop_depth..self.try_depth {
            self.emit(Op::TryEnd);
        }
    }

    /// `wait until cond` (until = true) or `wait while cond` (until = false).
    fn wait_loop(&mut self, cond: &Expr, until: bool, messages: bool) {
        let top = self.here();
        self.expr(cond);
        if until {
            self.emit(Op::Not);
        }
        let leave = self.emit(Op::JumpIfFalse(0));
        self.emit(Op::Yield { messages });
        self.emit(Op::Jump(top));
        let end = self.here();
        self.patch(leave, end);
    }

    /// Point every pending `next repeat` at the current position.
    fn finish_continues(&mut self) {
        let here = self.here();
        let pending = match self.loops.last_mut() {
            Some(ctx) => std::mem::take(&mut ctx.continues),
            None => Vec::new(),
        };
        for at in pending {
            self.patch(at, here);
        }
    }

    fn repeat(&mut self, kind: &RepeatKind, body: &[Stmt]) {
        self.loops.push(LoopCtx {
            try_depth: self.try_depth,
            ..LoopCtx::default()
        });
        match kind {
            RepeatKind::Forever => {
                let top = self.here();
                self.stmts(body);
                self.finish_continues();
                self.emit(Op::Jump(top));
            }
            RepeatKind::While(cond) => self.cond_loop(cond, false, body),
            RepeatKind::Until(cond) => self.cond_loop(cond, true, body),
            RepeatKind::Times(count) => {
                let counter = self.hidden("count");
                // Evaluate the count once. Adding 0 checks that it is a number.
                self.expr(count);
                self.emit(Op::Push("0".to_string()));
                self.emit(Op::Bin(BinOp::Add));
                self.emit(Op::Store(counter.clone()));

                let top = self.here();
                self.emit(Op::Load(counter.clone()));
                self.emit(Op::Push("0".to_string()));
                self.emit(Op::Bin(BinOp::Gt));
                let leave = self.emit(Op::JumpIfFalse(0));
                self.stmts(body);
                self.finish_continues();
                self.emit(Op::Load(counter.clone()));
                self.emit(Op::Push("1".to_string()));
                self.emit(Op::Bin(BinOp::Sub));
                self.emit(Op::Store(counter));
                self.emit(Op::Jump(top));
                let end = self.here();
                self.patch(leave, end);
            }
            RepeatKind::Each { what, var, of } => {
                // Take the array once: changing it inside the loop does not
                // change which keys the loop walks through (ARR-7).
                let array = self.hidden("each");
                let keys = self.hidden("keys");
                let index = self.hidden("index");
                self.expr(of);
                self.emit(Op::Store(array.clone()));
                self.emit(Op::EachStart {
                    array: array.clone(),
                    keys: keys.clone(),
                    index: index.clone(),
                    what: *what,
                });
                let top = self.here();
                self.emit(Op::EachNext {
                    array,
                    keys,
                    index,
                    var: var.clone(),
                    what: *what,
                });
                let leave = self.emit(Op::JumpIfFalse(0));
                self.stmts(body);
                self.finish_continues();
                self.emit(Op::Jump(top));
                let end = self.here();
                self.patch(leave, end);
            }
            RepeatKind::With {
                var,
                from,
                to,
                down,
                step: Some(step),
            } => {
                // `step n` (CTL-15): the counter moves by n; with `down to`,
                // a positive step counts down. The loop ends once the
                // counter passes the limit in the step's direction.
                let limit = self.hidden("limit");
                let by = self.hidden("step");
                self.expr(from);
                self.emit(Op::Push("0".to_string()));
                self.emit(Op::Bin(BinOp::Add));
                self.emit(Op::Store(var.clone()));
                self.expr(to);
                self.emit(Op::Push("0".to_string()));
                self.emit(Op::Bin(BinOp::Add));
                self.emit(Op::Store(limit.clone()));
                self.expr(step);
                self.emit(Op::Push("0".to_string()));
                self.emit(Op::Bin(BinOp::Add));
                self.emit(Op::Store(by.clone()));
                if *down {
                    self.emit(Op::Load(by.clone()));
                    self.emit(Op::Push("0".to_string()));
                    self.emit(Op::Bin(BinOp::Gt));
                    let keep = self.emit(Op::JumpIfFalse(0));
                    self.emit(Op::Push("0".to_string()));
                    self.emit(Op::Load(by.clone()));
                    self.emit(Op::Bin(BinOp::Sub));
                    self.emit(Op::Store(by.clone()));
                    let here = self.here();
                    self.patch(keep, here);
                }
                let top = self.here();
                self.emit(Op::Load(by.clone()));
                self.emit(Op::Push("0".to_string()));
                self.emit(Op::Bin(BinOp::Lt));
                let upward = self.emit(Op::JumpIfFalse(0));
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(limit.clone()));
                self.emit(Op::Bin(BinOp::Ge));
                let checked = self.emit(Op::Jump(0));
                let up_at = self.here();
                self.patch(upward, up_at);
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(limit));
                self.emit(Op::Bin(BinOp::Le));
                let join = self.here();
                self.patch(checked, join);
                let leave = self.emit(Op::JumpIfFalse(0));
                self.stmts(body);
                self.finish_continues();
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(by));
                self.emit(Op::Bin(BinOp::Add));
                self.emit(Op::Store(var.clone()));
                self.emit(Op::Jump(top));
                let end = self.here();
                self.patch(leave, end);
            }
            RepeatKind::With {
                var,
                from,
                to,
                down,
                step: None,
            } => {
                let limit = self.hidden("limit");
                self.expr(from);
                self.emit(Op::Push("0".to_string()));
                self.emit(Op::Bin(BinOp::Add));
                self.emit(Op::Store(var.clone()));
                self.expr(to);
                self.emit(Op::Push("0".to_string()));
                self.emit(Op::Bin(BinOp::Add));
                self.emit(Op::Store(limit.clone()));

                let top = self.here();
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(limit));
                self.emit(Op::Bin(if *down { BinOp::Ge } else { BinOp::Le }));
                let leave = self.emit(Op::JumpIfFalse(0));
                self.stmts(body);
                self.finish_continues();
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Push("1".to_string()));
                self.emit(Op::Bin(if *down { BinOp::Sub } else { BinOp::Add }));
                self.emit(Op::Store(var.clone()));
                self.emit(Op::Jump(top));
                let end = self.here();
                self.patch(leave, end);
            }
        }
        let end = self.here();
        if let Some(ctx) = self.loops.pop() {
            for at in ctx.exits {
                self.patch(at, end);
            }
        }
    }

    /// `repeat while cond` (negate = false) or `repeat until cond` (negate = true).
    fn cond_loop(&mut self, cond: &Expr, negate: bool, body: &[Stmt]) {
        let top = self.here();
        self.expr(cond);
        if negate {
            self.emit(Op::Not);
        }
        let leave = self.emit(Op::JumpIfFalse(0));
        self.stmts(body);
        self.finish_continues();
        self.emit(Op::Jump(top));
        let end = self.here();
        self.patch(leave, end);
    }

    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Literal(s) => {
                self.emit(Op::Push(s.clone()));
            }
            Expr::Var(name) if self.variables.contains(&name.to_lowercase()) => {
                self.load_element(name, &[]);
            }
            Expr::Var(name) => {
                self.emit(Op::Load(name.clone()));
            }
            Expr::The(name) => {
                self.emit(Op::The(name.clone()));
            }
            Expr::Neg(inner) => {
                self.expr(inner);
                self.emit(Op::Neg);
            }
            Expr::Not(inner) => {
                self.expr(inner);
                self.emit(Op::Not);
            }
            Expr::Binary { .. } => {
                // A long chain such as `"a" & cr & "b" & ...` nests to the
                // left: walk it with a loop, so thousands of links (observed:
                // a widget's base64 in an 850-line expression) don't use the
                // Rust stack (CMP-1). The bytecode is the same.
                let mut chain = Vec::new();
                let mut node = e;
                while let Expr::Binary { op, left, right } = node {
                    chain.push((*op, right.as_ref()));
                    node = left;
                }
                self.expr(node);
                for (op, right) in chain.into_iter().rev() {
                    match op {
                        // EXP-13: `and` and `or` stop at the left side when
                        // it decides, as OpenXTalk documents ("short-circuit
                        // evaluation"): `false and x` never evaluates x.
                        // The right side is made true or false by `not not`,
                        // which also checks that it is one.
                        BinOp::And => {
                            let to_false = self.emit(Op::JumpIfFalse(0));
                            self.expr(right);
                            self.emit(Op::Not);
                            self.emit(Op::Not);
                            let to_end = self.emit(Op::Jump(0));
                            let at = self.here();
                            self.patch(to_false, at);
                            self.emit(Op::Push("false".to_string()));
                            let end = self.here();
                            self.patch(to_end, end);
                        }
                        BinOp::Or => {
                            let to_right = self.emit(Op::JumpIfFalse(0));
                            self.emit(Op::Push("true".to_string()));
                            let to_end = self.emit(Op::Jump(0));
                            let at = self.here();
                            self.patch(to_right, at);
                            self.expr(right);
                            self.emit(Op::Not);
                            self.emit(Op::Not);
                            let end = self.here();
                            self.patch(to_end, end);
                        }
                        _ => {
                            self.expr(right);
                            self.emit(Op::Bin(op));
                        }
                    }
                }
            }
            // `binaryDecode(formats, data, tA, tB, ...)` writes into its
            // variables, so it can't be an ordinary call (BIN-11).
            // `screenRect()` is `the screenRect`, as in LiveCode (WIN-4).
            Expr::Call { name, args }
                if args.is_empty()
                    && [
                        "screenrect",
                        "screenrects",
                        "screenloc",
                        "screenmouseloc",
                        "menubutton",
                        "menuobject",
                    ]
                    .iter()
                    .any(|n| name.eq_ignore_ascii_case(n)) =>
            {
                self.emit(Op::The(name.to_lowercase()));
            }
            // One of two values (TBL-8): the condition, then a jump past
            // the value it doesn't take.
            Expr::Call { name, args } if name == CHOOSE && args.len() == 3 => {
                self.expr(&args[0]);
                let to_no = self.emit(Op::JumpIfFalse(0));
                self.expr(&args[1]);
                let to_end = self.emit(Op::Jump(0));
                let here = self.here();
                self.patch(to_no, here);
                self.expr(&args[2]);
                let here = self.here();
                self.patch(to_end, here);
            }
            Expr::Call { name, args }
                if name.eq_ignore_ascii_case("binarydecode")
                    && args.len() >= 3
                    && args[2..].iter().all(|a| matches!(a, Expr::Var(_))) =>
            {
                self.expr(&args[0]);
                self.expr(&args[1]);
                let vars = args[2..]
                    .iter()
                    .filter_map(|a| match a {
                        Expr::Var(v) => Some(v.clone()),
                        _ => None,
                    })
                    .collect();
                self.emit(Op::BinaryDecode(vars));
            }
            // `matchText(text, pattern, tA, ...)` too (REX-2).
            Expr::Call { name, args }
                if (name.eq_ignore_ascii_case("matchtext")
                    || name.eq_ignore_ascii_case("matchchunk"))
                    && args.len() >= 3
                    && args[2..].iter().all(|a| matches!(a, Expr::Var(_))) =>
            {
                self.expr(&args[0]);
                self.expr(&args[1]);
                let vars = args[2..].iter().filter_map(|a| match a {
                    Expr::Var(v) => Some(v.clone()),
                    _ => None,
                });
                self.emit(Op::Match {
                    places: name.eq_ignore_ascii_case("matchchunk"),
                    vars: vars.collect(),
                });
            }
            Expr::Call { name, args } => {
                // `within(button 1, point)` and `intersect(a, b)` are about
                // the objects, not their text (GEO-7).
                let objects = match name.to_lowercase().as_str() {
                    "within" => 1,
                    "intersect" => 2,
                    _ => 0,
                };
                for (i, a) in args.iter().enumerate() {
                    match a {
                        // `value("the short name of me", button 1)` is about
                        // the button, not its text (BTN-3).
                        Expr::Object(spec) if i == 1 && name.eq_ignore_ascii_case("value") => {
                            self.obj_spec(spec);
                        }
                        Expr::Object(spec) if i < objects => self.obj_spec(spec),
                        _ => self.expr(a),
                    }
                }
                self.emit(Op::Call {
                    name: name.clone(),
                    argc: args.len(),
                    value: true,
                    refs: arg_refs(args),
                });
            }
            Expr::Chunk { kind, sel, of } => {
                self.expr(of);
                let shape = self.selection(sel);
                self.emit(Op::Chunk { kind: *kind, shape });
            }
            Expr::Position { sel, of } => {
                self.expr(of);
                let shape = self.selection(sel);
                self.emit(Op::ElementOf(shape));
            }
            Expr::Count { kind, of } => {
                self.expr(of);
                self.emit(Op::Count(*kind));
            }
            Expr::Element { var, keys } => {
                for k in keys {
                    self.expr(k);
                }
                self.emit(Op::LoadElement {
                    name: var.clone(),
                    depth: keys.len(),
                });
            }
            Expr::ArrayLiteral(entries) => {
                for (k, v) in entries {
                    self.expr(k);
                    self.expr(v);
                }
                self.emit(Op::MakeArray {
                    count: entries.len(),
                });
            }
            Expr::ListLiteral(items) => {
                for item in items {
                    self.expr(item);
                }
                self.emit(Op::MakeList { count: items.len() });
            }
            Expr::Split {
                text: value,
                primary,
                secondary,
                ..
            }
            | Expr::Combine {
                array: value,
                primary,
                secondary,
            } => {
                self.expr(value);
                self.expr(primary);
                if let Some(second) = secondary {
                    self.expr(second);
                }
                let has_second = secondary.is_some();
                self.emit(if matches!(e, Expr::Split { .. }) {
                    Op::Split {
                        secondary: has_second,
                        as_set: matches!(e, Expr::Split { as_set: true, .. }),
                    }
                } else {
                    Op::Combine {
                        secondary: has_second,
                    }
                });
            }
            Expr::SplitTable { text, column } => {
                self.expr(text);
                self.emit(Op::SplitTable { column: *column });
            }
            Expr::CombineTable { array, column } => {
                self.expr(array);
                self.emit(Op::CombineTable { column: *column });
            }
            Expr::Json { of, pretty } => {
                self.expr(of);
                self.emit(Op::ToJson { pretty: *pretty });
            }
            Expr::Keys(of) => {
                self.expr(of);
                self.emit(Op::Keys);
            }
            Expr::MenuItemProp { prop, item, menu } => {
                self.expr(menu);
                self.expr(item);
                self.emit(Op::Menu(MenuOp::GetItem(*prop)));
            }
            Expr::MenuItemCount(menu) => {
                self.expr(menu);
                self.emit(Op::Menu(MenuOp::ItemCount));
            }
            Expr::ElementCount(of) => {
                self.expr(of);
                self.emit(Op::ElementCount);
            }
            Expr::Url(url) => {
                self.expr(url);
                self.emit(Op::ReadUrl);
            }
            Expr::IsStrictly {
                value,
                kind,
                negate,
            } => {
                self.expr(value);
                self.emit(Op::IsStrictly {
                    kind: *kind,
                    negate: *negate,
                });
            }
            Expr::As { value, kind } => {
                self.expr(value);
                self.emit(Op::As(*kind));
            }
            Expr::ThereIs { spec, negate } => {
                self.emit(Op::Probe(true));
                self.obj_spec(spec);
                self.emit(Op::Probe(false));
                self.emit(Op::Exists { negate: *negate });
            }
            Expr::MenuThere { item, menu, negate } => {
                self.expr(menu);
                if let Some(i) = item {
                    self.expr(i);
                }
                self.emit(Op::MenuThere {
                    has_item: item.is_some(),
                    negate: *negate,
                });
            }
            Expr::MenuText(menu) => {
                self.expr(menu);
                self.emit(Op::MenuText);
            }
            Expr::Now(format) => {
                self.emit(Op::Now(*format));
            }
            Expr::Convert { text, to } => {
                self.expr(text);
                self.emit(Op::Convert(to.clone()));
            }
            Expr::Filter { source, what, test } => match test {
                FilterTest::Pattern {
                    pattern,
                    keep,
                    regex,
                } => {
                    self.expr(source);
                    self.expr(pattern);
                    self.emit(Op::Filter(*what, *keep, *regex));
                }
                FilterTest::Where(condition) => {
                    // The test is worked out for each piece in turn as code
                    // of this handler, so it can call handlers and wait
                    // (FLT-3).
                    let whole = self.hidden("whole");
                    let pieces = self.hidden("pieces");
                    let passed = self.hidden("passed");
                    self.expr(source);
                    self.emit(Op::FilterSplit {
                        what: *what,
                        whole: whole.clone(),
                        pieces: pieces.clone(),
                    });
                    self.for_each_piece(&pieces, condition, &passed);
                    self.emit(Op::FilterJoin {
                        what: *what,
                        whole,
                        pieces,
                        passed,
                    });
                }
            },
            Expr::Replace { text, old, new } => {
                self.expr(text);
                self.expr(old);
                self.expr(new);
                self.emit(Op::Replace);
            }
            Expr::Sort {
                text,
                kind,
                descending,
                by,
                key,
            } => {
                let pieces = self.hidden("pieces");
                self.expr(text);
                self.emit(Op::SortSplit {
                    kind: *kind,
                    pieces: pieces.clone(),
                });
                let keys = match key {
                    None => None,
                    Some(key) => {
                        let keys = self.hidden("keys");
                        self.for_each_piece(&pieces, key, &keys);
                        Some(keys)
                    }
                };
                self.emit(Op::SortJoin {
                    kind: *kind,
                    pieces,
                    keys,
                    descending: *descending,
                    by: *by,
                });
            }
            Expr::IsType {
                value,
                check,
                negate,
            } => {
                self.expr(value);
                self.emit(Op::IsType {
                    check: *check,
                    negate: *negate,
                });
            }
            Expr::TheKey { name, key } => {
                self.expr(key);
                self.emit(Op::TheKey(name.clone()));
            }
            Expr::PropKey { name, key, of } => {
                self.obj_spec(of);
                self.expr(key);
                self.emit(Op::GetPropKey(name.clone()));
            }
            Expr::PathExists {
                path,
                folder,
                negate,
            } => {
                self.expr(path);
                self.emit(Op::PathExists {
                    folder: *folder,
                    negate: *negate,
                });
            }
            Expr::Within {
                point,
                rect,
                negate,
            } => {
                self.expr(point);
                self.expr(rect);
                self.emit(Op::Within { negate: *negate });
            }
            Expr::Among {
                needle,
                kind,
                haystack,
                negate,
            } => {
                self.expr(needle);
                self.expr(haystack);
                self.emit(Op::Among {
                    kind: *kind,
                    negate: *negate,
                });
            }
            Expr::IsArray { value, negate } => {
                self.expr(value);
                self.emit(Op::IsArray { negate: *negate });
            }
            Expr::Object(spec) => {
                self.obj_spec(spec);
                self.emit(Op::ObjValue);
            }
            Expr::ChunkProp { name, target } => {
                let (base, steps) = flatten_target(target);
                if let Base::Object(spec) = base {
                    self.obj_spec(spec);
                }
                let steps = self.chunk_operands(&steps);
                self.emit(Op::ChunkProp {
                    name: name.clone(),
                    steps,
                });
            }
            Expr::SelectionProp(name) => {
                self.emit(Op::ChunkProp {
                    name: name.clone(),
                    steps: Vec::new(),
                });
            }
            Expr::Prop { name, of } => {
                self.obj_spec(of);
                self.emit(Op::GetProp(name.clone()));
            }
            Expr::MeasureText { text, of, mode } => {
                self.expr(text);
                match mode {
                    Some(m) => self.expr(m),
                    None => {
                        self.emit(Op::Push(String::new()));
                    }
                }
                self.obj_spec(of);
                self.emit(Op::MeasureText);
            }
            Expr::Snapshot {
                of,
                rect,
                size,
                effects,
            } => {
                for given in [rect, size] {
                    match given {
                        Some(e) => self.expr(e),
                        None => {
                            self.emit(Op::Push(String::new()));
                        }
                    }
                }
                self.obj_spec(of);
                self.emit(Op::Snapshot(*effects));
            }
            Expr::ObjCount {
                kind,
                of,
                part,
                layer,
            } => {
                if let Some(o) = of {
                    self.obj_spec(o);
                }
                self.emit(Op::CountObjs {
                    kind: *kind,
                    has_of: of.is_some(),
                    part: part.clone(),
                    layer: *layer,
                });
            }
        }
    }
}

/// What a chunk of a target is a chunk of.
enum Base<'a> {
    Var(String),
    Object(&'a ObjSpec),
    /// An element of an array variable, with its keys.
    Element(String, &'a [Expr]),
}

/// Split a target into what it is based on (a variable or a field) and its
/// chunk steps, with the step nearest the base first.
fn flatten_target(target: &Target) -> (Base<'_>, Vec<(ChunkKind, &ChunkSel)>) {
    let mut steps = Vec::new();
    let mut current = target;
    let base = loop {
        match current {
            Target::Var(n) => break Base::Var(n.clone()),
            Target::Element { var, keys } => break Base::Element(var.clone(), keys),
            Target::Object(spec) => break Base::Object(spec),
            Target::Chunk { kind, sel, of } => {
                steps.push((*kind, sel));
                current = &**of;
            }
            // Never reached: `put_target` and `delete_target` take a
            // position, and chunks of one, first (ARR-17, ARR-18).
            Target::Position { of, .. } => current = &**of,
        }
    };
    steps.reverse();
    (base, steps)
}

/// What a stream command works on, once its name is on the stack (STR-1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TargetKind {
    File,
    Process,
    Stdin,
    Stdout,
    Stderr,
}

/// How much a `read` takes (STR-2); a count or text is on the stack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AmountKind {
    Count(CountUnit),
    Until,
    ToEnd,
}

/// The shape of a stream command (STR-1 to STR-5). Its values are on the
/// stack in this order: for `write` the data; the file or process name;
/// `at`; the count or the `until` text; `with message`; for `kill` the
/// signal, then the
/// process; for `launch` what to open, then the program.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StreamOp {
    Open {
        target: TargetKind,
        mode: OpenMode,
        binary: bool,
        has_encoding: bool,
        has_callback: bool,
    },
    Close(TargetKind),
    Read {
        from: TargetKind,
        has_at: bool,
        amount: AmountKind,
        has_message: bool,
    },
    Write {
        to: TargetKind,
        has_at: bool,
        at_end: bool,
        has_message: bool,
    },
    Kill {
        has_signal: bool,
    },
    Launch {
        kind: LaunchKind,
        has_with: bool,
    },
}

/// Which socket command an `Op::Socket` is (SCK-1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SocketOp {
    /// `secure` says whether the other side is verified.
    Open {
        datagram: bool,
        secure: Option<bool>,
    },
    Secure {
        verify: bool,
    },
    Close,
    Write,
    Read,
    Accept {
        datagram: bool,
        secure: Option<bool>,
    },
}

impl Compiler {
    /// Push the host to verify, the certificate, and the key, empty where
    /// not given (SCK-3); true if the other side is verified.
    fn secure(&mut self, how: &SecureStmt) -> bool {
        for given in [&how.host, &how.certificate, &how.key] {
            match given {
                Some(e) => self.expr(e),
                None => {
                    self.emit(Op::Push(String::new()));
                }
            }
        }
        !how.unverified
    }

    /// Push a stream's file or process name, and say which kind it is.
    fn stream_target(&mut self, target: &StreamTarget) -> TargetKind {
        match target {
            StreamTarget::File(e) => {
                self.expr(e);
                TargetKind::File
            }
            StreamTarget::Process(e) => {
                self.expr(e);
                TargetKind::Process
            }
            StreamTarget::Stdin => TargetKind::Stdin,
            StreamTarget::Stdout => TargetKind::Stdout,
            StreamTarget::Stderr => TargetKind::Stderr,
        }
    }

    /// A stream command (STR-1 to STR-5); a `read` puts what it read in
    /// `it`.
    fn stream(&mut self, cmd: &StreamStmt) {
        let op = match cmd {
            StreamStmt::Open {
                target,
                mode,
                binary,
                encoding,
                callback,
            } => {
                let target = self.stream_target(target);
                if let Some(e) = encoding {
                    self.expr(e);
                }
                if let Some(c) = callback {
                    self.expr(c);
                }
                StreamOp::Open {
                    target,
                    mode: *mode,
                    binary: *binary,
                    has_encoding: encoding.is_some(),
                    has_callback: callback.is_some(),
                }
            }
            StreamStmt::Close(target) => StreamOp::Close(self.stream_target(target)),
            StreamStmt::Read {
                from,
                at,
                amount,
                message,
            } => {
                let from = self.stream_target(from);
                if let Some(at) = at {
                    self.expr(at);
                }
                let amount = match amount {
                    ReadAmountExpr::Count(n, unit) => {
                        self.expr(n);
                        AmountKind::Count(*unit)
                    }
                    ReadAmountExpr::Until(t) => {
                        self.expr(t);
                        AmountKind::Until
                    }
                    ReadAmountExpr::ToEnd => AmountKind::ToEnd,
                };
                if let Some(m) = message {
                    self.expr(m);
                }
                StreamOp::Read {
                    from,
                    has_at: at.is_some(),
                    amount,
                    has_message: message.is_some(),
                }
            }
            StreamStmt::Write {
                data,
                to,
                at,
                at_end,
                message,
            } => {
                self.expr(data);
                let to = self.stream_target(to);
                if let Some(at) = at {
                    self.expr(at);
                }
                if let Some(m) = message {
                    self.expr(m);
                }
                StreamOp::Write {
                    to,
                    has_at: at.is_some(),
                    at_end: *at_end,
                    has_message: message.is_some(),
                }
            }
            StreamStmt::Kill { signal, process } => {
                if let Some(s) = signal {
                    self.expr(s);
                }
                self.expr(process);
                StreamOp::Kill {
                    has_signal: signal.is_some(),
                }
            }
            StreamStmt::Launch { what, kind, with } => {
                self.expr(what);
                if let Some(w) = with {
                    self.expr(w);
                }
                StreamOp::Launch {
                    kind: *kind,
                    has_with: with.is_some(),
                }
            }
        };
        self.emit(Op::Stream(op));
        // A read with no message waits for its data, which goes in `it`.
        if matches!(
            op,
            StreamOp::Read {
                has_message: false,
                ..
            }
        ) {
            self.emit(Op::Store("it".to_string()));
        }
    }
}

/// A position target as the expression that reads it (ARR-18).
fn position_expr(target: &Target) -> Expr {
    match target {
        Target::Var(name) => Expr::Var(name.clone()),
        Target::Element { var, keys } => Expr::Element {
            var: var.clone(),
            keys: keys.clone(),
        },
        Target::Position { sel, of } => Expr::Position {
            sel: sel.clone(),
            of: Box::new(position_expr(of)),
        },
        // A position is of a variable or an element only (the parser).
        Target::Object(spec) => Expr::Object(spec.clone()),
        Target::Chunk { kind, sel, of } => Expr::Chunk {
            kind: *kind,
            sel: sel.clone(),
            of: Box::new(position_expr(of)),
        },
    }
}

/// Whether a target is a chunk of an element by position (ARR-18).
fn is_chunk_of_position(target: &Target) -> bool {
    match target {
        Target::Chunk { of, .. } => {
            matches!(**of, Target::Position { .. }) || is_chunk_of_position(of)
        }
        _ => false,
    }
}
