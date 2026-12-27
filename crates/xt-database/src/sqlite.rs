//! The databases themselves. `rusqlite` (MIT) wraps SQLite's C functions,
//! so there is no `unsafe` here.

use std::path::PathBuf;

use rusqlite::fallible_iterator::FallibleIterator;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::types::{Null, ValueRef};
use rusqlite::{Connection, OpenFlags, Statement};
use xt_core::foreign::{self, ForeignCall, Handles};
use xt_core::{Value, ValueKind, XtError};

/// One value of a record, as SQLite keeps it.
#[derive(Debug, Clone)]
enum Cell {
    Null,
    Integer(i64),
    Real(f64),
    Text(Vec<u8>),
    Blob(Vec<u8>),
}

/// What a query found (DB-4). All of it is read at once, as OpenXTalk does,
/// so the number of records is known and moving back is possible.
#[derive(Debug)]
struct Cursor {
    database: u64,
    names: Vec<String>,
    types: Vec<&'static str>,
    records: Vec<Vec<Cell>>,
    /// The current record, from 0.
    at: usize,
    /// Moved past the last record, or to it with `moveToLastRecord`.
    ended: bool,
}

/// The databases and cursors open in one program.
#[derive(Default)]
pub struct Databases {
    databases: Handles<Connection>,
    cursors: Handles<Cursor>,
    /// Which files may be opened (DB-6); all if there is none.
    allowed: Option<fn(&str) -> bool>,
}

type Answer = Result<Value, XtError>;

impl Databases {
    /// Databases that open only the files `allowed` says yes to, by
    /// `openDatabase` or SQL's `ATTACH`: for a host whose files must be
    /// fetched before SQLite sees them (DB-6).
    pub fn only_files(allowed: fn(&str) -> bool) -> Databases {
        Databases {
            allowed: Some(allowed),
            ..Databases::default()
        }
    }

    pub fn open_count(&self) -> usize {
        self.databases.count()
    }

    /// Whether any database has changes not yet committed.
    pub fn in_transaction(&self) -> bool {
        self.databases.iter().any(|(_, d)| !d.is_autocommit())
    }

    /// Answer a call that came as text from an engine in another program
    /// (FGN-4), with the answer as text.
    pub fn call_by_wire(&mut self, name: &str, args: &str) -> Result<String, XtError> {
        let known = crate::FUNCTIONS.iter().find(|f| f.name == name);
        let known = known.ok_or_else(|| not_ours(name))?;
        let call = ForeignCall {
            library: crate::LIBRARY,
            name: known.name,
            args: foreign::from_wire(args)?,
        };
        Ok(foreign::answer_to_wire(&self.call(&call)))
    }

    /// Answer a call. A mistake in the SQL comes back as text, and a number
    /// that isn't open is an error that stops the script, as in OpenXTalk.
    pub fn call(&mut self, call: &ForeignCall) -> Answer {
        let args = Args(&call.args);
        match call.name {
            "openDatabase" => Ok(self.open(&args)),
            "openDatabases" => Ok(numbers(self.databases.iter().map(|(n, _)| n))),
            "closeDatabase" => {
                let number = args.number(0);
                self.databases.remove(number).ok_or_else(no_database)?;
                self.cursors.retain(|c| c.database != number);
                Ok(Value::default())
            }
            "databaseType" => self.database(&args).map(|_| Value::from("SQLITE")),
            "databaseTableNames" => {
                let sql = "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY rowid";
                let found = select(self.database(&args)?, sql, &[]);
                Ok(found.map_or_else(failed, |f| joined(&f.records, b"\t", b"\n")))
            }
            "commitDatabase" => self.end_transaction(&args, "COMMIT"),
            "rollBackDatabase" => self.end_transaction(&args, "ROLLBACK"),
            "executeSQL" => {
                let database = self.database(&args)?;
                let done = execute(database, &args.text(1), args.from(2));
                Ok(done.map_or_else(message, |n| Value::from(n.to_string())))
            }
            "dataFromQuery" => {
                let database = self.databases.get(args.number(2)).ok_or_else(no_database)?;
                let or = |n: usize, usual: &[u8]| match args.bytes(n) {
                    given if given.is_empty() => usual.to_vec(),
                    given => given,
                };
                let found = select(database, &args.text(3), args.from(4));
                Ok(found.map_or_else(failed, |f| joined(&f.records, &or(0, b"\t"), &or(1, b"\n"))))
            }
            "queryDatabase" => {
                let number = args.number(0);
                let found = select(self.database(&args)?, &args.text(1), args.from(2));
                Ok(match found {
                    Ok(mut cursor) => {
                        cursor.database = number;
                        Value::from(self.cursors.add(cursor).to_string())
                    }
                    Err(problem) => message(problem),
                })
            }
            "databaseCursors" => {
                let number = args.number(0);
                self.database(&args)?;
                let of_it = self.cursors.iter().filter(|(_, c)| c.database == number);
                Ok(numbers(of_it.map(|(n, _)| n)))
            }
            "closeCursor" => {
                let cursor = self.cursors.remove(args.number(0));
                cursor.ok_or_else(no_cursor).map(|_| Value::default())
            }
            name => {
                let cursor = self.cursors.get_mut(args.number(0));
                cursor.ok_or_else(no_cursor)?.call(name, &args)
            }
        }
    }

    fn database(&self, args: &Args) -> Result<&Connection, XtError> {
        self.databases.get(args.number(0)).ok_or_else(no_database)
    }

    /// `openDatabase("sqlite", path, options)` (DB-1).
    fn open(&mut self, args: &Args) -> Value {
        if !args.text(0).trim().eq_ignore_ascii_case("sqlite") {
            return Value::from("revdberr,invalid database type");
        }
        // OpenXTalk's long form has the options after three empty places.
        let options: Vec<String> = args
            .from(2)
            .iter()
            .flat_map(|v| v.text().split(','))
            .map(|o| o.trim().to_lowercase())
            .collect();
        if options.iter().any(|o| o == "extensions") {
            return Value::from("revdberr,SQLite extensions can't be loaded");
        }
        let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE;
        if options.iter().any(|o| o == "uri") {
            flags |= OpenFlags::SQLITE_OPEN_URI;
        }
        let path = args.text(1);
        if self
            .allowed
            .is_some_and(|allowed| !may_open(&path, allowed))
        {
            return Value::from("revdberr,unable to open database file");
        }
        let opened = Connection::open_with_flags(local_path(&path), flags).and_then(|mut d| {
            if let Some(allowed) = self.allowed {
                d.authorizer(Some(move |asked: AuthContext<'_>| match asked.action {
                    AuthAction::Attach { filename } if !may_open(filename, allowed) => {
                        Authorization::Deny
                    }
                    // A name worked out as the SQL runs isn't told here.
                    AuthAction::Unknown { code, .. } if code == ATTACH => Authorization::Deny,
                    _ => Authorization::Allow,
                }))?;
            }
            Ok(d)
        });
        match opened {
            Ok(database) => Value::from(self.databases.add(database).to_string()),
            Err(problem) => message(problem),
        }
    }

    /// With no transaction there is nothing to end, which isn't a mistake.
    fn end_transaction(&self, args: &Args, sql: &str) -> Answer {
        let database = self.database(args)?;
        if database.is_autocommit() {
            return Ok(Value::default());
        }
        let done = database.execute_batch(sql);
        Ok(done.map_or_else(message, |()| Value::default()))
    }
}

impl Cursor {
    fn call(&mut self, name: &str, args: &Args) -> Answer {
        let last = self.records.len().saturating_sub(1);
        let empty = self.records.is_empty();
        Ok(match name {
            "numberOfRecords" => Value::from(self.records.len().to_string()),
            "currentRecord" => Value::from(self.at.to_string()),
            "queryIsAtStart" => truth(self.at == 0),
            "queryIsAtEnd" => truth(empty || self.ended),
            "moveToFirstRecord" => {
                self.at = 0;
                self.ended = false;
                truth(!empty)
            }
            "moveToLastRecord" => {
                self.at = last;
                self.ended = true;
                truth(!empty)
            }
            // It stays on the last record, but has ended: what a loop
            // `repeat until queryIsAtEnd(...)` waits for (DB-4).
            "moveToNextRecord" => {
                let more = self.at < last;
                self.ended = !more;
                self.at += usize::from(more);
                truth(more)
            }
            "moveToPreviousRecord" => {
                let more = self.at > 0;
                self.at -= usize::from(more);
                self.ended = self.ended && !more;
                truth(more)
            }
            "databaseID" => Value::from(self.database.to_string()),
            "databaseColumnCount" => Value::from(self.names.len().to_string()),
            "databaseColumnNames" => Value::from(self.names.join(",")),
            "databaseColumnTypes" => Value::from(self.types.join(",")),
            "databaseColumnNamed" => {
                let wanted = args.text(1);
                let column = self
                    .names
                    .iter()
                    .position(|n| n.eq_ignore_ascii_case(&wanted));
                match column {
                    Some(column) => self.cell(column),
                    None => Value::from("revdberr,invalid column name"),
                }
            }
            "databaseColumnNumbered" | "databaseColumnIsNull" => {
                let column = args.number(1) as usize;
                if column == 0 || column > self.names.len() {
                    return Ok(Value::from("revdberr,invalid column number"));
                }
                if name == "databaseColumnNumbered" {
                    return Ok(self.cell(column - 1));
                }
                let record = self.records.get(self.at);
                truth(record.is_none_or(|r| matches!(r[column - 1], Cell::Null)))
            }
            _ => return Err(not_ours(name)),
        })
    }

    fn cell(&self, column: usize) -> Value {
        let record = self.records.get(self.at);
        record.map_or_else(Value::default, |r| given(r[column].bytes()))
    }
}

impl Cell {
    fn read(value: ValueRef<'_>) -> Cell {
        match value {
            ValueRef::Null => Cell::Null,
            ValueRef::Integer(n) => Cell::Integer(n),
            ValueRef::Real(n) => Cell::Real(n),
            ValueRef::Text(t) => Cell::Text(t.to_vec()),
            ValueRef::Blob(b) => Cell::Blob(b.to_vec()),
        }
    }

    fn bytes(&self) -> Vec<u8> {
        match self {
            Cell::Null => Vec::new(),
            Cell::Integer(n) => n.to_string().into_bytes(),
            Cell::Real(n) => real_text(*n).into_bytes(),
            Cell::Text(bytes) | Cell::Blob(bytes) => bytes.clone(),
        }
    }
}

/// Give the statement its `:1`, `:2`... SQLite sees those as names, so the
/// same one may be used twice. Text goes in as UTF-8, data as a blob, and a
/// variable that was never set as NULL (DB-3).
fn bind(statement: &mut Statement, values: &[Value]) -> rusqlite::Result<()> {
    for i in 1..=statement.parameter_count() {
        let name = statement.parameter_name(i).map(|n| n[1..].to_string());
        let number = name.and_then(|n| n.parse::<usize>().ok()).unwrap_or(i);
        if let Some(value) = number.checked_sub(1).and_then(|n| values.get(n)) {
            match value {
                Value::Data(bytes) => statement.raw_bind_parameter(i, bytes.as_bytes())?,
                v if v.kind() == Some(ValueKind::Nothing) => {
                    statement.raw_bind_parameter(i, Null)?
                }
                v => statement.raw_bind_parameter(i, v.text())?,
            }
        }
    }
    Ok(())
}

/// Run one statement or several, and count the records they changed (DB-2).
fn execute(database: &Connection, sql: &str, values: &[Value]) -> rusqlite::Result<u64> {
    let before = database.total_changes();
    let mut batch = rusqlite::Batch::new(database, sql);
    while let Some(mut statement) = batch.next()? {
        bind(&mut statement, values)?;
        let mut rows = statement.raw_query();
        while rows.next()?.is_some() {}
    }
    Ok(database.total_changes() - before)
}

/// Run a query and read all it finds.
fn select(database: &Connection, sql: &str, values: &[Value]) -> rusqlite::Result<Cursor> {
    let mut statement = database.prepare(sql)?;
    bind(&mut statement, values)?;
    let names: Vec<String> = statement.column_names().map(|n| n.to_string()).collect();
    let mut records = Vec::new();
    let mut rows = statement.raw_query();
    while let Some(row) = rows.next()? {
        let mut record = Vec::with_capacity(names.len());
        for column in 0..names.len() {
            record.push(Cell::read(row.get_ref(column)?));
        }
        records.push(record);
    }
    // The first record's kinds stand for the columns'.
    let types = (0..names.len())
        .map(|c| match records.first().map(|r| &r[c]) {
            Some(Cell::Integer(_)) => "INTEGER",
            Some(Cell::Real(_)) => "FLOAT",
            Some(Cell::Blob(_)) => "BLOB",
            _ => "STRING",
        })
        .collect();
    Ok(Cursor {
        database: 0,
        names,
        types,
        records,
        at: 0,
        ended: false,
    })
}

fn joined(records: &[Vec<Cell>], column: &[u8], row: &[u8]) -> Value {
    let lines: Vec<Vec<u8>> = records
        .iter()
        .map(|r| r.iter().map(Cell::bytes).collect::<Vec<_>>().join(column))
        .collect();
    given(lines.join(row))
}

/// Bytes for the script (DB-5): plain ASCII as text; anything else as the
/// bytes themselves, as in OpenXTalk, whose scripts use `textDecode`.
fn given(bytes: Vec<u8>) -> Value {
    match String::from_utf8(bytes) {
        Ok(text) if text.is_ascii() => Value::from(text),
        Ok(text) => Value::Data(std::rc::Rc::new(xt_core::Bytes::new(text.into_bytes()))),
        Err(e) => Value::Data(std::rc::Rc::new(xt_core::Bytes::new(e.into_bytes()))),
    }
}

/// A real number as SQLite writes it: 15 digits, always with a point.
fn real_text(n: f64) -> String {
    if !n.is_finite() {
        return if n > 0.0 { "Inf" } else { "-Inf" }.to_string();
    }
    let scientific = format!("{n:.14e}");
    let (digits, power) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let power: i32 = power.parse().unwrap_or(0);
    let trim = |s: &str| {
        let short = s.trim_end_matches('0');
        format!("{short}{}", if short.ends_with('.') { "0" } else { "" })
    };
    if (-4..15).contains(&power) {
        let text = format!("{n:.*}", (14 - power).max(1) as usize);
        trim(&text)
    } else {
        let sign = if power < 0 { '-' } else { '+' };
        format!("{}e{sign}{:02}", trim(digits), power.abs())
    }
}

fn truth(yes: bool) -> Value {
    Value::from(if yes { "True" } else { "False" })
}

fn numbers(list: impl Iterator<Item = u64>) -> Value {
    let list: Vec<String> = list.map(|n| n.to_string()).collect();
    Value::from(list.join(","))
}

/// What went wrong, in SQLite's words.
fn message(problem: rusqlite::Error) -> Value {
    Value::from(match problem {
        rusqlite::Error::SqliteFailure(_, Some(text)) => text,
        rusqlite::Error::SqlInputError { msg, .. } => msg,
        other => other.to_string(),
    })
}

fn failed(problem: rusqlite::Error) -> Value {
    Value::from(format!(
        "revdberr,Database Error: {}",
        message(problem).text()
    ))
}

/// SQLite's number for the action "attach a database".
const ATTACH: i32 = rusqlite::ffi::SQLITE_ATTACH;

/// Whether a database may be opened: one in memory or a temporary one, or
/// a file that is allowed. A URI's file is what is between `file:` and `?`.
fn may_open(path: &str, allowed: fn(&str) -> bool) -> bool {
    let file = path.strip_prefix("file:").unwrap_or(path);
    let file = file.split('?').next().unwrap_or_default();
    path.is_empty() || file == ":memory:" || allowed(path) || allowed(file)
}

/// A path with a leading `~/` as the person's home folder.
fn local_path(path: &str) -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    match (path.strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(path),
    }
}

fn not_ours(name: &str) -> XtError {
    XtError::new(format!("{name} isn't a database function"))
}

fn no_database() -> XtError {
    XtError::new("revdberr,invalid connection id")
}

fn no_cursor() -> XtError {
    XtError::new("revdberr,invalid cursor id")
}

/// A call's arguments; one left out is empty.
struct Args<'a>(&'a [Value]);

impl<'a> Args<'a> {
    fn text(&self, n: usize) -> String {
        self.0
            .get(n)
            .map(|v| v.text().to_string())
            .unwrap_or_default()
    }
    fn bytes(&self, n: usize) -> Vec<u8> {
        self.0
            .get(n)
            .map(|v| v.bytes().into_owned())
            .unwrap_or_default()
    }
    /// 0, which is never a number of ours, when it isn't one.
    fn number(&self, n: usize) -> u64 {
        self.text(n).trim().parse().unwrap_or(0)
    }
    fn from(&self, n: usize) -> &'a [Value] {
        self.0.get(n..).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db_1_a_path_can_start_at_the_home_folder() {
        assert!(!local_path("~/a.db").starts_with("~"));
        assert_eq!(local_path("/x/~/a.db"), PathBuf::from("/x/~/a.db"));
        assert_eq!(local_path(":memory:"), PathBuf::from(":memory:"));
    }
}
