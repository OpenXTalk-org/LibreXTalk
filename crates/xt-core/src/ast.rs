//! The syntax tree: what the parser produces and the compiler consumes.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    Concat,      // &
    ConcatSpace, // &&
    Add,
    Sub,
    Mul,
    Div,
    IntDiv, // div
    Mod,    // mod
    Eq,     // =  is
    Ne,     // <> is not
    Lt,
    Gt,
    Le,
    Ge,
    Contains,   // a contains b
    BeginsWith, // a begins with b (OPR-2)
    EndsWith,   // a ends with b (OPR-2)
    IsIn,       // a is in b
    IsNotIn,    // a is not in b
    And,
    Or,
    /// `a ^ b`: a raised to the power b (OPR-1).
    Pow,
}

/// What `select` selects (SEL-1): a chunk of a field, all its text, or
/// the place before or after either.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectWhat {
    /// `None` for `text of <field>`: all of it.
    pub chunk: Option<(ChunkKind, Expr, Option<Expr>)>,
    pub field: ObjSpec,
    /// `before` (Some(false)) or `after` (Some(true)): an insertion point.
    pub point: Option<bool>,
}

/// How `find` matches (FND-1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FindMode {
    /// At the start of a word (plain `find`).
    WordStart,
    /// Anywhere (`find string`, `find chars`).
    Anywhere,
    /// Whole words (`find whole`, `find word`, `find words`).
    Whole,
}

/// What `filter` goes through (FLT-1, FLT-2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FilterWhat {
    /// Lines or items.
    Chunk(ChunkKind),
    /// An array's elements, chosen by their keys.
    Keys,
    /// An array's elements, chosen by their values.
    Elements,
}

/// How `filter` chooses.
#[derive(Debug, Clone, PartialEq)]
pub enum FilterTest {
    /// By a wildcard pattern (FLT-1) or a regular expression (REX-4): keep
    /// what matches, or what doesn't.
    Pattern {
        pattern: Box<Expr>,
        keep: bool,
        regex: bool,
    },
    /// `where <expression>` (FLT-3), worked out for each piece with the
    /// piece in the variable `each`.
    Where(Box<Expr>),
}

/// What `relayer` puts a control beside or in (LYR-1).
#[derive(Debug, Clone, PartialEq)]
pub enum LayerTarget {
    Object(ObjSpec),
    /// `layer 3`: the control at that layer of the same card.
    Layer(Expr),
}

/// Where `relayer` puts a control (LYR-1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayerPlace {
    /// Beside a control, in the same card or group as it.
    Before,
    After,
    /// Inside a card or a group.
    Front,
    Back,
}

/// How `sort` orders (TXT-2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SortType {
    /// Alphabetically, ignoring case (`text`, also `international`).
    Text,
    /// By value; text that is not a number goes after the numbers.
    Numeric,
    /// By date and time (`datetime`).
    DateTime,
}

/// A kind of value, as `is strictly` asks about it and `as` makes it
/// (TYP-3, TYP-4), with LiveCode 11's words (observed in OXT-Beyond 9.7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Nothing,
    Boolean,
    Integer,
    Real,
    /// `as a number`: a real (only `as` takes it).
    Number,
    String,
    BinaryString,
    Array,
    /// An array made as a list, keyed 1 to N (ARR-15).
    Sequence,
    /// An array made as a dictionary, or keyed otherwise (ARR-15).
    Dictionary,
}

/// What `x is a <type>` checks (TYP-1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TypeCheck {
    Number,
    Integer,
    Point,
    Rect,
    Boolean,
    Color,
    /// Any date or time `convert` can read (DAT-5).
    Date,
    /// `is an ascii string` (TYP-2): every character below 128.
    Ascii,
    /// `is a sequence` (ARR-16): an array keyed 1 to N, or an empty one
    /// made as a sequence.
    Sequence,
    /// `is a dictionary` (ARR-16): an array with elements, or an empty one
    /// made as a sequence or a dictionary.
    Dictionary,
    /// `is a numeric sequence` (ARR-16): keyed by whole numbers with none
    /// missing, from any start, or an empty one made as a sequence.
    NumericSequence,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// A string or number literal, as text.
    Literal(String),
    /// A variable or constant name, in its original spelling.
    Var(String),
    /// `the result` (the only `the` form so far).
    The(String),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// A call to a user-defined function: `name(args)`.
    Call {
        name: String,
        args: Vec<Expr>,
    },
    /// An element of an array variable: `a["k"]`, `a["k"][2]` (ARR-1).
    /// Each key is an expression; its text is the key.
    Element {
        var: String,
        keys: Vec<Expr>,
    },
    /// `{"name": "Ada", "age": 36}`: an array literal, as in LiveCode 10.
    /// Each key's text is its key (ARR-8).
    ArrayLiteral(Vec<(Expr, Expr)>),
    /// `["red", "green"]`: a sequence literal, an array with keys 1, 2, ...
    /// (ARR-9).
    ListLiteral(Vec<Expr>),
    /// The new value of a `split` (ARR-10): `text` cut at `primary` into an
    /// array with keys 1, 2, ..., or, with `secondary`, each piece cut at
    /// its first `secondary` into a key and a value.
    Split {
        text: Box<Expr>,
        primary: Box<Expr>,
        secondary: Option<Box<Expr>>,
        /// `as set`: each piece becomes a key whose value is `true` (ARR-12).
        as_set: bool,
    },
    /// `split x by row` or `by column` (DLM-2): an array of the table's rows
    /// or columns, by the rowDelimiter and columnDelimiter.
    SplitTable {
        text: Box<Expr>,
        column: bool,
    },
    /// `combine x by row` or `by column` (DLM-2): the reverse.
    CombineTable {
        array: Box<Expr>,
        column: bool,
    },
    /// The new value of a `combine` (ARR-11): the reverse of `split`.
    Combine {
        array: Box<Expr>,
        primary: Box<Expr>,
        secondary: Option<Box<Expr>>,
    },
    /// `the JSON of x`, `the minified JSON of x`, `the prettified JSON of x`
    /// (JSN-5).
    Json {
        of: Box<Expr>,
        pretty: bool,
    },
    /// `the keys of a`: the keys, one per line (ARR-4).
    Keys(Box<Expr>),
    /// `the checkMark of menuItem 2 of menu "View"` (MNU-10).
    MenuItemProp {
        prop: ItemProp,
        item: Box<Expr>,
        menu: Box<Expr>,
    },
    /// `the number of menuItems of menu "Edit"` (MNU-11).
    MenuItemCount(Box<Expr>),
    /// `the number of elements in a` (ARR-5).
    ElementCount(Box<Expr>),
    /// `x is an array`, `x is not an array` (ARR-6).
    IsArray {
        value: Box<Expr>,
        negate: bool,
    },
    /// `x is [not] strictly a boolean` (TYP-3): how the value was made.
    IsStrictly {
        value: Box<Expr>,
        kind: ValueKind,
        negate: bool,
    },
    /// `x as an integer` (TYP-4): the value converted, or an error.
    As {
        value: Box<Expr>,
        kind: ValueKind,
    },
    /// The text of a container with every `old` replaced by `new`,
    /// ignoring case (TXT-1). `replace` puts it back.
    Replace {
        text: Box<Expr>,
        old: Box<Expr>,
        new: Box<Expr>,
    },
    /// The lines or items of a text, or the keys or elements of an array,
    /// that pass a test, or that don't (FLT-1 to FLT-3). `filter` puts
    /// them back, into another container, or into `it`.
    Filter {
        source: Box<Expr>,
        what: FilterWhat,
        test: FilterTest,
    },
    /// The lines or items of a text, sorted (TXT-2). `key`, if given, is
    /// worked out for each piece with the piece in the variable `each`.
    Sort {
        text: Box<Expr>,
        kind: ChunkKind,
        descending: bool,
        by: SortType,
        key: Option<Box<Expr>>,
    },
    /// `the dragData["text"]` (DRG-1): one entry of a global array
    /// property.
    TheKey {
        name: String,
        key: Box<Expr>,
    },
    /// `the moveCircular["centerY"] of image 1` (PRP-10): one entry of an
    /// array custom property.
    PropKey {
        name: String,
        key: Box<Expr>,
        of: ObjSpec,
    },
    /// `there is a file "x"`, `there is no folder "y"` (URL-4).
    PathExists {
        path: Box<Expr>,
        folder: bool,
        negate: bool,
    },
    /// `the mouseLoc is within the rect of button 1` (OPR-4).
    Within {
        point: Box<Expr>,
        rect: Box<Expr>,
        negate: bool,
    },
    /// `x is among the items of y`, `is not among the lines of` (OPR-3).
    Among {
        needle: Box<Expr>,
        kind: ChunkKind,
        haystack: Box<Expr>,
        negate: bool,
    },
    /// `measureText(tText, button "OK", "size")` (MSR-2): the room text
    /// needs in an object's font.
    MeasureText {
        text: Box<Expr>,
        of: ObjSpec,
        mode: Option<Box<Expr>>,
    },
    /// The picture of an object as a PNG file (SNP-1), for `export snapshot`
    /// and `import snapshot`: all of it, or a rect of it, in the card's
    /// coordinates, and drawn at another size if one is given.
    Snapshot {
        of: ObjSpec,
        rect: Option<Box<Expr>>,
        size: Option<Box<Expr>>,
        effects: bool,
    },
    /// `there is a button "OK"`, `there is no card 9` (OBJ-20).
    ThereIs {
        spec: ObjSpec,
        negate: bool,
    },
    /// `there is a menu "Font"`, `there is no menuItem "Copy" in menu
    /// "Edit"` (MNU-19), as in HyperCard.
    MenuThere {
        item: Option<Box<Expr>>,
        menu: Box<Expr>,
        negate: bool,
    },
    /// `menu "Font"` as a value: its items, one per line (MNU-20).
    MenuText(Box<Expr>),
    /// `url "file:notes.txt"`: what a file or URL holds (URL-1).
    Url(Box<Expr>),
    /// `the date`, `the long time`, `the internet date`, ... (DAT-1).
    Now(crate::datetime::Format),
    /// A date or time read from text and shown in one or more formats,
    /// joined with spaces; the text unchanged if it is not a date (DAT-2).
    Convert {
        text: Box<Expr>,
        to: Vec<crate::datetime::Format>,
    },
    /// `x is a number`, `x is not an integer`, ... (TYP-1).
    IsType {
        value: Box<Expr>,
        check: TypeCheck,
        negate: bool,
    },
    /// A chunk of a string: `word 2 of x`, `the last line of x`.
    Chunk {
        kind: ChunkKind,
        sel: ChunkSel,
        of: Box<Expr>,
    },
    /// An element of a list by its position (ARR-17), as xTalk Builder
    /// writes it: `element 2 of tList`, `element -1 of tList`, `the last
    /// element of tList`, `elements 2 to 4 of tList`.
    Position {
        sel: ChunkSel,
        of: Box<Expr>,
    },
    /// `the number of words in x`
    Count {
        kind: ChunkKind,
        of: Box<Expr>,
    },
    /// An object in a value position: `button 1`, `me`. A field gives its
    /// text, and any other object gives its reference.
    Object(ObjSpec),
    /// `the label of button 1`
    Prop {
        name: String,
        of: ObjSpec,
    },
    /// `the textStyle of word 2 of field 1` (STY-3), `the htmlText of line
    /// 1 to 2 of field 1` (STY-4): a property of a chunk of a field.
    ChunkProp {
        name: String,
        target: Box<Target>,
    },
    /// `the textStyle of the selection` (STY-9)
    SelectionProp(String),
    /// `the number of buttons of card 2`
    ObjCount {
        kind: ObjKind,
        of: Option<ObjSpec>,
        /// A scripted kind: `the number of Counters` (PRT-2).
        part: Option<String>,
        /// `card field 1` or `bg field 1` (OBJ-30): `Card` or `Background`.
        layer: Option<ObjKind>,
    },
}

/// A kind of object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjKind {
    Stack,
    Background,
    Card,
    Group,
    Button,
    Field,
    Scrollbar,
    Image,
    Graphic,
    /// The generic kind. `part 2`, `control 2`, and `widget 2` mean the
    /// second control of any kind; `create part` makes a plain part (OBJ-13).
    Part,
    /// A sound stored in a stack. Resource objects have no rect (OBJ-14).
    AudioClip,
    /// A movie stored in a stack.
    VideoClip,
}

/// The picture of an `answer` or `ask` (DLG-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogIcon {
    Error,
    Warning,
    Information,
    Question,
}

impl DialogIcon {
    pub fn word(self) -> &'static str {
        match self {
            DialogIcon::Error => "error",
            DialogIcon::Warning => "warning",
            DialogIcon::Information => "information",
            DialogIcon::Question => "question",
        }
    }

    /// Its picture's number, MetaCard's and OpenXTalk's alike (ICN-2).
    pub fn number(self) -> i64 {
        match self {
            DialogIcon::Error => 996,
            DialogIcon::Warning => 995,
            DialogIcon::Information => 997,
            DialogIcon::Question => 998,
        }
    }
}

/// The dialog forms of `answer` and `ask` beyond buttons and text (DLG-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogForm {
    /// `answer file`: choose an existing file to open.
    AnswerFile,
    /// `ask file`: choose a name and place to save a file.
    AskFile,
    /// `answer folder` (also `answer directory`): choose a folder.
    AnswerFolder,
    /// `answer files`: choose one or more existing files, one path a
    /// line (DLG-9). A host that can't pick several gives one.
    AnswerFiles,
    /// `answer program`: choose a program, as its path (DLG-10): an `.app`
    /// bundle on macOS, an executable elsewhere.
    AnswerProgram,
    /// `answer color`: choose a color.
    AnswerColor,
    /// `answer effect`: choose a visual effect.
    AnswerEffect,
}

/// How to pick one object of a kind.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjSel {
    /// A number or a name, decided when the script runs: `button 1`, `button "OK"`.
    At(Box<Expr>),
    /// `card id 12`
    Id(Box<Expr>),
    Ordinal(Ordinal),
    /// `next card`
    Next,
    /// `previous card`
    Prev,
    /// `recent card`, the card shown before this one (PSH-4)
    Recent,
}

/// Which object a script means.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjSpec {
    Me,
    /// `the target`
    Target,
    /// `the selectedField` or `the foundField` after `of`: the field itself,
    /// as in `the long id of the selectedField` (SEL-12). `true` for the
    /// selected one.
    RangeField(bool),
    /// `this card`, or `this card of stack "x"` (OBJ-27)
    This(ObjKind, Option<Box<ObjSpec>>),
    Find {
        kind: ObjKind,
        sel: ObjSel,
        /// The container, as in `button 1 of card 2`.
        of: Option<Box<ObjSpec>>,
        /// A scripted kind (PRT-2): `Counter 1` finds the first control
        /// that is a Counter. `kind` is then `Part`.
        part: Option<String>,
        /// `card field 1` or `bg field 1` (OBJ-30): `Card` or `Background`.
        layer: Option<ObjKind>,
    },
    /// Any other expression that holds a reference, such as a variable.
    Value(Box<Expr>),
    /// `the templateButton` and its relatives (TPL-1).
    Template(ObjKind),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChunkKind {
    Char,
    Word,
    Item,
    Line,
    /// A row of a table (TBL-6): split by the rowDelimiter (DLM-1), a
    /// return unless set, so the same as a line by default.
    Row,
    /// A byte (BIN-4): the same as a character in binary data, where every
    /// character is one byte.
    Byte,
    /// A UTF-16 code unit (CHK-28): a character, or half of one past U+FFFF.
    CodeUnit,
    /// A word or symbol, as a script has them (CHK-17).
    Token,
    /// A word by the Unicode word rules, without punctuation (CHK-22).
    TrueWord,
    /// A run of text between spaces, tabs, and returns (CHK-23); a quoted
    /// string is one, as for words.
    Segment,
    /// A sentence, with the spaces after it (CHK-24).
    Sentence,
    /// A paragraph: the text between returns (CHK-25), whatever the
    /// lineDelimiter is.
    Paragraph,
    /// One cell of a row of a table: the text between columnDelimiters,
    /// tabs unless set (TBL-7, DLM-1). A script names it with `cell a,b`,
    /// which is a cell of a row.
    Cell,
    /// A table's column (TBL-6): the same cell of every row, one a row.
    /// It isn't one run of the text, so reading, putting into, and deleting
    /// it go line by line.
    Column,
}

/// The name of an expression that chooses between two values: `args` are
/// the condition, the value when true, and the value when false. It has a
/// space, so no script can call it; the parser makes it for `cell a,b`,
/// whose order depends on the field (TBL-8).
pub const CHOOSE: &str = "choose between";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ordinal {
    /// `first` is 1 through `tenth`, which is 10.
    Nth(usize),
    Last,
    Middle,
    Any,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChunkSel {
    Ordinal(Ordinal),
    /// `word 3`, `item i + 1`
    At(Box<Expr>),
    /// `word 2 to 4`
    Range(Box<Expr>, Box<Expr>),
}

/// Where `put` can store a value: a variable, or a chunk of one.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Var(String),
    /// An element of an array variable: `put 1 into a["count"]` (ARR-2).
    Element {
        var: String,
        keys: Vec<Expr>,
    },
    /// A field: `put "x" into field 1`.
    Object(ObjSpec),
    Chunk {
        kind: ChunkKind,
        sel: ChunkSel,
        of: Box<Target>,
    },
    /// `put x into element 2 of tList`, `delete element 1 of tList`
    /// (ARR-17): `of` is a variable or an element of an array variable.
    Position {
        sel: ChunkSel,
        of: Box<Target>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
    Into,
    Before,
    After,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WaitUnit {
    Ticks,
    Seconds,
    Milliseconds,
    /// libreXTalk's own, to match `the microseconds` (SYN-2); OpenXTalk
    /// has none.
    Microseconds,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RepeatKind {
    Forever,
    While(Expr),
    Until(Expr),
    Times(Expr),
    With {
        var: String,
        from: Expr,
        to: Expr,
        down: bool,
        /// `step n` (CTL-15); by 1 when absent.
        step: Option<Expr>,
    },
    /// `repeat for each key k in a`, `repeat for each element e in a` (ARR-7).
    Each {
        what: EachWhat,
        var: String,
        of: Expr,
    },
}

/// HyperCard's menu commands, kept as written; the VM does the work on the
/// menu buttons of the topStack's menubar (CLAUDE.md 5.24).
#[derive(Debug, Clone, PartialEq)]
pub enum MenuCmd {
    /// `create menu "Tools"`
    Create(Expr),
    /// `delete menu "Tools"`, `delete menuItem 2 of menu "Tools"`
    Delete { item: Option<Expr>, menu: Expr },
    /// `put "A,B" into menu "Tools" [with menuMessages "a,b"]`, also
    /// `before`/`after`, and `put "X" into menuItem 2 of menu "Tools"`
    Put {
        value: Expr,
        placement: Placement,
        item: Option<Expr>,
        menu: Expr,
        messages: Option<Expr>,
    },
    /// `enable menu "Tools"`, `disable menuItem "Erase" of menu "Tools"`
    Enable {
        on: bool,
        item: Option<Expr>,
        menu: Expr,
    },
    /// `doMenu "Copy"`, `doMenu "Copy", "Edit"`
    DoMenu { item: Expr, menu: Option<Expr> },
    /// `set the checkMark of menuItem 2 of menu "View" to true` (MNU-10)
    SetItem {
        prop: ItemProp,
        item: Expr,
        menu: Expr,
        value: Expr,
    },
}

/// A property of one menu item (MNU-10), as in HyperCard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ItemProp {
    /// `true` when the item shows a check mark.
    CheckMark,
    Enabled,
    /// The shortcut letter (Command or Control plus it), or empty.
    CommandChar,
    /// The item's label.
    Name,
    /// The message the item sends when chosen, or empty.
    MenuMessage,
}

impl ItemProp {
    pub fn from_word(word: &str) -> Option<Self> {
        Some(match word.to_lowercase().as_str() {
            "checkmark" => ItemProp::CheckMark,
            "enabled" => ItemProp::Enabled,
            "commandchar" | "cmdchar" => ItemProp::CommandChar,
            "name" | "label" | "text" => ItemProp::Name,
            "menumessage" | "menumsg" => ItemProp::MenuMessage,
            _ => return None,
        })
    }
}

/// What `repeat for each` walks through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EachWhat {
    Key,
    Element,
    /// `repeat for each line l in tText` (and word, item, char) (CTL-8).
    Chunk(ChunkKind),
}

#[derive(Debug, Clone, PartialEq)]
pub enum WaitKind {
    For(Expr, WaitUnit),
    Until(Expr),
    While(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExitKind {
    /// `exit handlerName`: leave the current handler.
    Handler,
    /// `exit repeat`
    Repeat,
    /// `exit to top`: stop everything.
    ToTop,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    /// Line in the source, counting from 0.
    pub line: usize,
    pub kind: StmtKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    /// `breakpoint` (DBG-1).
    Breakpoint,
    /// `clear` (SEL-20): delete what is selected.
    ClearSelected,
    /// `compact <stack>` (CMP-2).
    Compact(ObjSpec),
    /// `revert [<stack>]` (RVT-1).
    Revert(ObjSpec),
    /// `seek to|relative <n> in file <path>` (STR-9).
    Seek {
        offset: Expr,
        relative: bool,
        file: Expr,
    },
    /// `reset the templateButton` (TPL-2).
    ResetTemplate(ObjKind),
    /// `put <expr> [into|before|after <variable or chunk>]`
    Put {
        value: Expr,
        target: Option<(Placement, Target)>,
    },
    /// `set the itemDelimiter to ";"`
    Set {
        prop: String,
        value: Expr,
    },
    /// `delete word 2 of x`
    Delete(Target),
    /// `try ... catch name ... end try`
    Try {
        body: Vec<Stmt>,
        var: Option<String>,
        catch_body: Vec<Stmt>,
        /// `finally`: runs after the body or the catch (CTL-14).
        finally_body: Vec<Stmt>,
    },
    /// `throw "message"`
    Throw(Expr),
    /// `do "uname -m" as shell`
    Do {
        script: Expr,
        language: String,
    },
    /// `do tJS as javascript [in <object>]` (JS-1): run JavaScript in the
    /// page, or (later) in a browser part.
    DoJavaScript {
        script: Expr,
        target: Option<ObjSpec>,
    },
    /// `do tScript`: run xTalk statements in the current handler (DO-1).
    DoScript(Expr),
    /// `debugDo` (DBG-13): in a paused handler.
    DebugDo(Expr),
    /// `set the label of button 1 to "Go"`
    /// `set the textStyle of word 2 of field 1 to "bold"` (STY-3)
    SetChunkProp {
        prop: String,
        target: Target,
        value: Expr,
    },
    /// `set the textSize of the selection to 20` (STY-9)
    SetSelectionProp {
        prop: String,
        value: Expr,
    },
    /// `print this card from 0,0 to 100,100 into 72,72,300,300` (PRN-1)
    Print {
        what: PrintWhat,
        from: Option<(Expr, Expr)>,
        into: Option<Expr>,
    },
    /// `open printing` and the rest (PRN-2)
    Printing(Printing),
    /// `open printing to pdf "a.pdf" with options tInfo` (PRN-6)
    PrintToPdf {
        file: Expr,
        options: Option<Expr>,
    },
    /// `mark all cards`, `unmark all cards` (MRK-2)
    MarkAll(bool),
    /// `mark cards where <condition>` (MRK-3)
    MarkWhere(bool, Expr),
    /// `mark cards by finding "x" in field "y"` (MRK-4)
    MarkFinding {
        on: bool,
        mode: FindMode,
        text: Expr,
        field: Option<ObjSpec>,
    },
    SetObjProp {
        prop: String,
        target: ObjSpec,
        value: Expr,
    },
    /// `create button "OK" in card 2`
    Create {
        /// `create invisible button`: made hidden (OBJ-22).
        invisible: bool,
        kind: ObjKind,
        name: Option<Expr>,
        parent: Option<ObjSpec>,
        /// A scripted kind to create (PRT-2); `kind` is then `Part`.
        part: Option<String>,
        /// `create widget "x" as "kind"` (OXT-9): the widget's kind.
        as_kind: Option<Expr>,
    },
    /// `set the dragData["text"] to v` (DRG-1).
    SetTheKey {
        prop: String,
        key: Expr,
        value: Expr,
    },
    /// `set the p["k"] of obj to v` (PRP-10).
    SetPropKey {
        prop: String,
        key: Expr,
        target: ObjSpec,
        value: Expr,
    },
    /// `dispatch [function] "msg" [to obj] [with a, b]` (DSP-1).
    Dispatch {
        /// `dispatch function`: to a function, not a command (DSP-3).
        function: bool,
        message: Expr,
        target: Option<ObjSpec>,
        args: Vec<Expr>,
    },
    /// `place group "Nav" onto card 3`, or `remove ... from card 3` when the
    /// last is false (OBJ-33)
    PlaceGroup(ObjSpec, ObjSpec, bool),
    /// `relayer <control> before|after|to front of|to back of <object>`
    /// (LYR-1).
    Relayer {
        control: ObjSpec,
        place: LayerPlace,
        target: LayerTarget,
    },
    /// `delete button 1`
    DeleteObj(ObjSpec),
    /// `go to card 2`
    /// `go <card> [with visual effect <effect>]`
    Go(ObjSpec, Option<Effect>),
    /// `go back 2`, `go forth`, `go start card` (HIS-2, HIS-3): how far, or
    /// one card
    GoHistory(crate::history::Step, Option<Expr>, Option<Effect>),
    /// `visual [effect] <effect>` (VFX-2)
    VisualEffect(Effect),
    /// `send mouseUp to button 1`
    Send {
        message: Expr,
        target: ObjSpec,
        /// `send ... in 2 seconds` (TMR-1): when, from now.
        delay: Option<(Expr, WaitUnit)>,
    },
    /// `call "handler args" [of <object>]` (CAL-1): the object's handler,
    /// with `the target` and the default stack left as they are.
    CallHandler {
        message: Expr,
        target: Option<ObjSpec>,
    },
    /// `cancel <message id>` (TMR-3)
    Cancel(Expr),
    /// `put <value> into|after url <url>` (URL-2): `append` for `after`.
    PutUrl {
        value: Expr,
        url: Expr,
        append: bool,
    },
    /// `start using stack "Lib"`, `stop using stack "Lib"` (LIB-7).
    /// `insert script of x into front`, `remove script of x from back` (LIB-8)
    PathScript {
        target: ObjSpec,
        front: bool,
        insert: bool,
    },
    UsingStack {
        target: ObjSpec,
        start: bool,
    },
    /// `start editing group 1`, `stop editing` (EDT-1).
    EditGroup {
        target: Option<ObjSpec>,
        start: bool,
    },
    /// `choose browse tool` (TL-1).
    Choose(String),
    /// `choose (tName) tool` (TL-2).
    ChooseValue(Expr),
    /// `start player "x"`, `stop player "x"` (PRT-11).
    StartStop {
        target: ObjSpec,
        start: bool,
    },
    /// `start using file "counter.xtpart"`, `stop using file ...` (PRT-7).
    UsingFile {
        path: Expr,
        start: bool,
    },
    /// `start using font file "x.ttf" [globally]`, `stop using font file`
    /// (FNT-8).
    UsingFont {
        path: Expr,
        start: bool,
        globally: bool,
    },
    /// `beep [n]` (SND-1)
    Beep(Option<Expr>),
    /// `quit [exitCode]` (QIT-1).
    Quit(Option<Expr>),
    /// `click at 100,200 [with shiftKey]` (EVT-7): as if the person
    /// clicked there.
    ClickAt {
        loc: Expr,
        keys: Vec<String>,
    },
    /// `drag from 10,10 to 50,60 [with shiftKey]` (EVT-8): as if the person
    /// pressed, moved, and let go.
    Drag {
        from: Expr,
        to: Expr,
        keys: Vec<String>,
    },
    /// A statement read and set aside: it does nothing but hand the host
    /// this warning, so the rest of the script still compiles and runs
    /// (WIN-18: HyperCard's palette windows).
    Warn(String),
    /// `play stop [audioClip|videoClip]` and `play [audioClip|videoClip]
    /// <sound> [looping] [tempo <n>] [<notes>]` (SND-2).
    Play(PlayStmt),
    /// `select ...` (SEL-1): `None` for `select empty`.
    Select(Option<SelectWhat>),
    /// `select word 2 of line 3 of field 1`: a chunk within a chunk (SEL-1).
    SelectChunk {
        target: Target,
        point: Option<bool>,
    },
    /// `select button 1 and button 2` (SEL-8).
    /// `group button 1 and button 2`; none: what is selected (GRP-1)
    Group(Vec<ObjSpec>),
    /// `ungroup group 1`; none: what is selected (GRP-2)
    Ungroup(Option<ObjSpec>),
    /// `clone invisible button 1 as "x"` (CPY-1)
    CloneObj {
        object: ObjSpec,
        invisible: bool,
        name: Option<Expr>,
    },
    /// `copy button 1`, `copy button 1 to card 2`, `cut button 1` (CPY-2, CPY-3)
    CopyObj {
        objects: Vec<ObjSpec>,
        to: Option<ObjSpec>,
        cut: bool,
    },
    Paste,
    SelectObjects(Vec<ObjSpec>),
    /// Several statements from one line, such as `show button 1 at 10,10`
    /// (OBJ-24).
    Seq(Vec<Stmt>),
    /// The socket commands (SCK-1).
    Socket(SocketStmt),
    /// Files, processes, and standard input and output (STR-1 to STR-6).
    Stream(StreamStmt),
    /// A statement read for compatibility that does nothing here yet, such
    /// as `start editing group 1` (EDT-1).
    Nothing,
    /// `create folder <path>` (URL-5).
    CreateFolder(Expr),
    /// `post data to url address` (URL-13).
    PostUrl {
        data: Expr,
        url: Expr,
    },
    /// `delete url address` (URL-13).
    DeleteUrl(Expr),
    /// `delete file <path>`, `delete folder <path>` (URL-9).
    DeletePath {
        path: Expr,
        folder: bool,
    },
    /// `rename [file|folder|directory] <path> to <new path>` (SYS-2).
    RenamePath {
        from: Expr,
        to: Expr,
    },
    /// `put ... into|before|after the selection` (SEL-6).
    PutSelection {
        value: Expr,
        placement: Placement,
    },
    /// `focus [on] <object>` or `focus on nothing` (SEL-5).
    Focus(Option<ObjSpec>),
    /// `grab me` (EVT-21): the control follows the pointer until the
    /// button is let go.
    Grab(ObjSpec),
    /// `find [whole | string | ...] <text> [in <field>]` (FND-1)
    Find {
        mode: FindMode,
        text: Expr,
        field: Option<ObjSpec>,
    },
    /// `lock screen` (true) or `unlock screen [with visual effect ...]`
    /// (false) (SCR-1, VFX-3)
    LockScreen(bool, Option<Effect>),
    /// `lock screen for visual effect in rect <rect>` (VFX-16).
    LockScreenIn(Expr),
    /// The same for an object's rect, as `hide ... with visual effect` does
    /// (VFX-17); for a stack, its whole window.
    LockScreenFor(ObjSpec),
    /// `lock messages` (true) or `unlock messages` (false), and the other
    /// things LiveCode locks: `moves`, `cursor`, `recent`, `menus`,
    /// `colorMap`, `clipboard`, `error dialogs` (LCK-1, LCK-2).
    Lock {
        what: String,
        on: bool,
    },
    /// `pass mouseUp`
    Pass(String),
    /// `answer "Sure?" with "Yes" or "No"`
    Answer {
        icon: Option<DialogIcon>,
        prompt: Expr,
        buttons: Vec<Expr>,
    },
    /// `pick multiple "Cards:" from field 1 with "Cancel" or "OK"`, MediaTalk's
    /// list dialog (PCK-1).
    Pick {
        multiple: bool,
        prompt: Expr,
        list: Expr,
        buttons: Vec<Expr>,
        /// `at x,y`: where to show it.
        at: Option<Expr>,
    },
    /// `ask "Name?" with "Anon"`
    Ask {
        icon: Option<DialogIcon>,
        prompt: Expr,
        default: Option<Expr>,
    },
    /// `answer file "Open:" of type "txt"`, `ask file "Save as:" with "a.txt"`,
    /// `answer folder`, `answer color`, `answer effect`, `answer record`.
    /// Every part is optional; which parts a form takes is up to the parser.
    Dialog {
        form: DialogForm,
        prompt: Option<Expr>,
        default: Option<Expr>,
        types: Vec<Expr>,
    },
    /// `save stack "Demo" [as "demo.xtstack.html"]` (SFM-4)
    SaveStack {
        target: ObjSpec,
        path: Option<Expr>,
    },
    /// `open stack "demo.xtstack.html"` (SFM-5)
    OpenStack(Expr),
    /// `delete variable a` or `delete variable a["k"]` (ARR-3). The target
    /// is a variable or one of its elements.
    DeleteVar(Target),
    /// `modal stack "x"`, `palette stack "x"`, `go stack "x" as modeless`:
    /// give a stack a mode and open it (WIN-2).
    /// `subscribe [<object>] to <topics> with message <name>` (PUB-1), or
    /// with no message, `unsubscribe [<object>] from <topics>`.
    Subscribe {
        who: ObjSpec,
        topics: Expr,
        message: Option<Expr>,
    },
    /// `popup button "x" [at <point>]` (MNU-30).
    PopupButton {
        button: ObjSpec,
        at: Expr,
    },
    /// `publish <topic> with <value>` (PUB-3).
    Publish {
        topic: Expr,
        value: Expr,
    },
    StackMode {
        target: ObjSpec,
        mode: String,
    },
    /// `close stack "x"`, `close this stack` (WIN-3).
    CloseStack(ObjSpec),
    /// HyperCard's menu commands (MNU-5 to MNU-9).
    Menu(MenuCmd),
    /// `get <expr>` stores the value in `it`.
    Get(Expr),
    /// A bare expression typed at the prompt: evaluate it and show the result.
    Eval(Expr),
    /// A message to a user-defined handler: `name arg1 arg2` or `name a, b`.
    Call {
        name: String,
        args: Vec<Expr>,
    },
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    Repeat {
        kind: RepeatKind,
        body: Vec<Stmt>,
    },
    Wait(WaitKind),
    /// `wait ... with messages` (CTL-14): events are handled meanwhile.
    WaitWithMessages(WaitKind),
    Return(Option<Expr>),
    /// `return x for value` or `return x for error` (HND-18).
    ReturnFor {
        value: Expr,
        error: bool,
    },
    Exit(ExitKind),
    NextRepeat,
    Global(Vec<String>),
    /// `switch [subject] ... end switch` (CTL-9). Each case has its value
    /// (`None` for `default`) and its statements; control falls through to
    /// the next case's statements until `break`.
    Switch {
        subject: Option<Expr>,
        cases: Vec<(Option<Expr>, Vec<Stmt>)>,
    },
    /// `break`: leave the innermost `switch`.
    Break,
    /// `local a, b = 5` (VAR-1): each name, and its first value if given.
    Local(Vec<(String, Option<Expr>)>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct HandlerDef {
    pub name: String,
    /// Declared `private` (HND-19): only its own script can call it.
    pub private: bool,
    pub is_function: bool,
    /// `getProp` or `setProp` (PRP-5), else `None` for `on` and `function`.
    pub prop: Option<PropHandler>,
    pub params: Vec<String>,
    /// `getProp mySet[pKey]`, `setProp mySet[pKey] pValue` (PRP-11): the key
    /// is named in brackets, and is the first of the params.
    pub keyed: bool,
    pub body: Vec<Stmt>,
    pub line: usize,
}

/// Which kind of property handler a definition is (PRP-5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropHandler {
    Get,
    Set,
}

/// The key a handler is filed under in a handler table. Property handlers
/// get their own keys (`getprop foo`), with a space no handler name can
/// have, so `getProp foo` and `on foo` can live side by side. Functions have
/// theirs too: see `function_key`.
pub fn handler_key(name: &str, prop: Option<PropHandler>) -> String {
    match prop {
        None => name.to_lowercase(),
        Some(PropHandler::Get) => format!("getprop {}", name.to_lowercase()),
        Some(PropHandler::Set) => format!("setprop {}", name.to_lowercase()),
    }
}

/// The key of a `function` handler (HND-21). Commands are filed under their
/// plain names, which are also the messages that run them.
pub fn function_key(name: &str) -> String {
    format!("function {}", name.to_lowercase())
}

impl HandlerDef {
    pub fn key(&self) -> String {
        if self.is_function {
            function_key(&self.name)
        } else {
            handler_key(&self.name, self.prop)
        }
    }

    /// What kind of handler this is, in words.
    pub fn kind_word(&self) -> &'static str {
        match (self.prop, self.is_function) {
            (Some(PropHandler::Get), _) => "getProp",
            (Some(PropHandler::Set), _) => "setProp",
            (None, true) => "function",
            (None, false) => "command",
        }
    }
}

/// A parsed script: handler definitions plus any loose statements, which
/// run in order as an implicit main handler (spec DO-2).
#[derive(Debug, Clone, PartialEq)]
pub struct Script {
    pub handlers: Vec<HandlerDef>,
    pub main: Vec<Stmt>,
    /// `part ... end part` definitions (PRT-1).
    pub parts: Vec<PartDefAst>,
}

/// `part Counter [plural Counters] [extends group] ... end part` (PRT-1).
#[derive(Debug, Clone, PartialEq)]
pub struct PartDefAst {
    pub name: String,
    pub plural: Option<String>,
    /// More plurals and singular synonyms (PRT-12): `plural cards, cds
    /// synonyms cd`. Only the standard kinds have them for now.
    pub plural_synonyms: Vec<String>,
    pub synonyms: Vec<String>,
    /// The kind it extends, as written; `part` (a plain part) if none.
    pub extends: String,
    pub props: Vec<PropDecl>,
    /// `messages mouseUp, returnInField` (PRT-16): the messages the engine
    /// and the page send to its instances, as written; a kind that
    /// extends it receives them too.
    pub messages: Vec<String>,
    pub contains: Vec<ChildDecl>,
    pub handlers: Vec<HandlerDef>,
    /// `local` outside its handlers (VAR-5): each name, and its first value.
    pub locals: Vec<(String, Option<Expr>)>,
    pub line: usize,
}

/// `property count default 0 type integer` (PRT-3).
#[derive(Debug, Clone, PartialEq)]
pub struct PropDecl {
    /// Lowercase.
    pub name: String,
    /// As the declaration wrote it (`foreColor`), for an IDE to show (IDE-5).
    pub shown: String,
    pub default: String,
    /// Lowercase; `text` if none was given.
    pub ty: String,
    /// PRT-22: the values an IDE offers in a menu (`choices "left,center,
    /// right"`), as written; empty for any value. A hint, not a check:
    /// other values can still be set, as other dialects allow.
    pub choices: String,
}

/// A line of `contains ... end contains` (PRT-4): `button "plus" at 92,0
/// size 24,24 with label "+"`.
#[derive(Debug, Clone, PartialEq)]
pub struct ChildDecl {
    /// The kind, as written: a built-in kind or a scripted one.
    pub kind: String,
    pub name: String,
    pub at: Option<(f64, f64)>,
    pub size: Option<(f64, f64)>,
    /// Properties, lowercase name and value.
    pub with: Vec<(String, String)>,
}

/// A socket command (SCK-1). `message` is `with message <name>`: the
/// command goes on in the background and sends that message when done.
#[derive(Debug, Clone, PartialEq)]
pub enum SocketStmt {
    /// `open [datagram | secure] socket [from "host:port"] [to] "host:port"
    /// [with message m]`, and how a secure one is made.
    Open {
        to: Expr,
        from: Option<Expr>,
        datagram: bool,
        secure: Option<Box<SecureStmt>>,
        message: Option<Expr>,
    },
    /// `secure socket s`, one already open (SCK-3).
    Secure { socket: Expr, how: Box<SecureStmt> },
    /// `close socket s`
    Close { socket: Expr },
    /// `write data to socket s [with message m]`
    Write {
        data: Expr,
        socket: Expr,
        message: Option<Expr>,
    },
    /// `read from socket s [until text | for n [chars | bytes]] [with
    /// message m]`; with neither, what has arrived.
    Read {
        socket: Expr,
        until: Option<Expr>,
        count: Option<Expr>,
        message: Option<Expr>,
    },
    /// `accept [datagram] connections on port p with message m`
    Accept {
        port: Expr,
        datagram: bool,
        /// With the certificate and key to show (SCK-7).
        secure: Option<Box<SecureStmt>>,
        message: Expr,
    },
}

/// How a socket is made secure (SCK-3): `without verification`, `with
/// verification [for host h]`, `using certificate c and key k`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SecureStmt {
    pub unverified: bool,
    pub host: Option<Expr>,
    pub certificate: Option<Expr>,
    pub key: Option<Expr>,
}

/// What a stream command works on (STR-1).
#[derive(Debug, Clone, PartialEq)]
pub enum StreamTarget {
    /// `file <path>`
    File(Expr),
    /// `process <command line>`
    Process(Expr),
    Stdin,
    Stdout,
    Stderr,
}

/// How a file or process is opened (STR-1): `for [text | binary] read |
/// write | append | update | neither`; `update` when not given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenMode {
    Read,
    Write,
    Append,
    Update,
    /// A process run with no pipes to it (STR-4).
    Neither,
}

/// How much `read` takes (STR-2).
#[derive(Debug, Clone, PartialEq)]
pub enum ReadAmountExpr {
    /// `for <n> [chars | bytes | lines]`
    Count(Expr, CountUnit),
    /// `until <text>`, the text included.
    Until(Expr),
    /// `until eof`, `until end`, or `until empty`: everything left.
    ToEnd,
}

/// The unit of `read ... for <n>` (STR-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountUnit {
    Chars,
    Bytes,
    Lines,
}

/// What `launch` opens (STR-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchKind {
    /// `launch <program>`
    App,
    /// `launch document <file>`, in the program that opens it.
    Document,
    /// `launch url <address>`, in the web browser.
    Url,
}

/// A stream command (STR-1 to STR-6).
#[derive(Debug, Clone, PartialEq)]
pub enum StreamStmt {
    /// `open file|process x [for [<encoding>] [text|binary] <mode>]`
    Open {
        target: StreamTarget,
        mode: OpenMode,
        binary: bool,
        /// `for "UTF-8" text read`: how its text is stored (STR-1).
        encoding: Option<Expr>,
        /// `with callback <handler>` on a process (STR-8).
        callback: Option<Expr>,
    },
    /// `close file|process x`
    Close(StreamTarget),
    /// `read from file|process|stdin x [at <position>] for ... | until ...`
    Read {
        from: StreamTarget,
        at: Option<Expr>,
        amount: ReadAmountExpr,
        /// `with message <name>`: go on at once, and send the message
        /// with the name and the data when it is read (STR-6).
        message: Option<Expr>,
    },
    /// `write <data> to file|process|stdout|stderr x [at <position> | at
    /// end | at eof]`; `at_end` for the last two.
    Write {
        data: Expr,
        to: StreamTarget,
        at: Option<Expr>,
        at_end: bool,
        /// `with message <name>`: sent with the name once written (STR-6).
        message: Option<Expr>,
    },
    /// `kill [<signal>] process <name>`
    Kill { signal: Option<Expr>, process: Expr },
    /// `launch [document | url] <what> [with <program>]`
    Launch {
        what: Expr,
        kind: LaunchKind,
        with: Option<Expr>,
    },
}

/// Which kind of clip `play` names, if it says (SND-2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClipKind {
    Any,
    Audio,
    Video,
}

/// `play` (SND-2).
#[derive(Debug, Clone, PartialEq)]
pub enum PlayStmt {
    Stop,
    Sound {
        kind: ClipKind,
        what: Box<Expr>,
        looping: bool,
        tempo: Option<Box<Expr>>,
        notes: Option<Box<Expr>>,
    },
}

/// A visual effect in a script.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Known when the script was read, in its plain form (VFX-1).
    Fixed(String),
    /// Worked out when the script runs, such as `visual effect tEffect very
    /// fast`: the expression, and the words after it (VFX-11).
    Computed(Box<Expr>, String),
}

/// What `print` prints (PRN-1).
#[derive(Debug, Clone, PartialEq)]
pub enum PrintWhat {
    /// One card, or every card of a stack.
    Object(ObjSpec),
    /// Every card of the current stack, or only its marked ones.
    Cards { marked: bool },
    /// This many cards from the current one on.
    Count(Expr),
}

/// The commands around `print` (PRN-2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Printing {
    Open,
    Close,
    Cancel,
    Break,
    Reset,
}
