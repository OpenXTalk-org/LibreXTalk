//! SQLite databases (DB-1 to DB-5): the first library outside the engine
//! (FGN-1), and a trial for calling C libraries in general.
//!
//! The engine knows the functions from [`FUNCTIONS`]. Whoever hosts it keeps
//! a [`Databases`] and passes the calls on to it. The two sides share only
//! values and numbers, so they need not be in the same program: the web
//! engine has only the list (built without the `sqlite` feature, so no C),
//! and the native app around it has the databases.

use xt_core::foreign::ForeignFn;
use xt_core::Interpreter;

#[cfg(feature = "sqlite")]
mod sqlite;
#[cfg(feature = "sqlite")]
pub use sqlite::Databases;

/// The library's name in a `ForeignCall`.
pub const LIBRARY: &str = "database";

const fn plain(name: &'static str, synonym: &'static str) -> ForeignFn {
    ForeignFn {
        name,
        synonym,
        files: false,
        path: None,
        variables: None,
    }
}

/// With values for `:1`, `:2`... in variables named from this argument on.
const fn with_variables(name: &'static str, synonym: &'static str, first: usize) -> ForeignFn {
    ForeignFn {
        variables: Some(first),
        ..plain(name, synonym)
    }
}

/// Every function: our name, which is OpenXTalk's without `rev`, and
/// OpenXTalk's as its synonym (maintainer, 2026-12-26).
pub const FUNCTIONS: &[ForeignFn] = &[
    // SQL can open more files itself (`ATTACH`), so a script needs leave to
    // use any file, not only this one (DB-1).
    ForeignFn {
        files: true,
        path: Some(1),
        ..plain("openDatabase", "revOpenDatabase")
    },
    plain("closeDatabase", "revCloseDatabase"),
    plain("openDatabases", "revOpenDatabases"),
    plain("databaseType", "revDatabaseType"),
    plain("databaseTableNames", "revDatabaseTableNames"),
    plain("commitDatabase", "revCommitDatabase"),
    plain("rollBackDatabase", "revRollBackDatabase"),
    with_variables("executeSQL", "revExecuteSQL", 2),
    with_variables("dataFromQuery", "revDataFromQuery", 4),
    with_variables("queryDatabase", "revQueryDatabase", 2),
    plain("closeCursor", "revCloseCursor"),
    plain("databaseCursors", "revDatabaseCursors"),
    plain("databaseID", "revDatabaseID"),
    plain("numberOfRecords", "revNumberOfRecords"),
    plain("currentRecord", "revCurrentRecord"),
    plain("queryIsAtStart", "revQueryIsAtStart"),
    plain("queryIsAtEnd", "revQueryIsAtEnd"),
    plain("moveToFirstRecord", "revMoveToFirstRecord"),
    plain("moveToLastRecord", "revMoveToLastRecord"),
    plain("moveToNextRecord", "revMoveToNextRecord"),
    plain("moveToPreviousRecord", "revMoveToPreviousRecord"),
    plain("databaseColumnCount", "revDatabaseColumnCount"),
    plain("databaseColumnNames", "revDatabaseColumnNames"),
    plain("databaseColumnTypes", "revDatabaseColumnTypes"),
    plain("databaseColumnNamed", "revDatabaseColumnNamed"),
    plain("databaseColumnNumbered", "revDatabaseColumnNumbered"),
    plain("databaseColumnIsNull", "revDatabaseColumnIsNull"),
];

/// Tell the engine about the functions. The host must also answer them.
pub fn register(interp: &mut Interpreter) {
    interp.register_foreign(LIBRARY, FUNCTIONS);
}
