//! Databases as scripts use them (DB-1 to DB-5, FGN-1 to FGN-3). What they
//! should give was seen in OXT-Beyond 9.7.1 on 2026-12-26. All of them are
//! in memory, so nothing is written to the disk.

use xt_core::foreign::ForeignCall;
use xt_core::{Host, HostReply, Interpreter, Pending, Status, Value, XtError};
use xt_database::Databases;

#[derive(Default)]
struct Out {
    said: Vec<String>,
    databases: Databases,
}

impl Host for Out {
    fn message(&mut self, text: &str) {
        self.said.push(text.to_string());
    }
    fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
        Pending::Ready(self.databases.call(call))
    }
}

/// Run a script with a database open in `d`, holding three records.
fn run(script: &str) -> Result<Vec<String>, String> {
    let start = "put openDatabase(\"sqlite\", \":memory:\") into d\n\
        executeSQL d, \"create table t (id integer primary key, name text, num real, data)\"\n\
        executeSQL d, \"insert into t (name, num) values ('O''Hara', 2.5), ('Two', 7), (null, null)\"\n";
    let mut interp = Interpreter::new();
    xt_database::register(&mut interp);
    let mut out = Out::default();
    interp
        .run_source(&format!("{start}{script}"), &mut out)
        .map_err(|e| e.message)?;
    Ok(out.said)
}

#[test]
fn db_1_opening_and_closing() {
    let said = run("put d is an integer\n\
         put databaseType(d) && databaseTableNames(d) && (openDatabases() is d)\n\
         put openDatabase(\"nope\", \"x\")\n\
         put openDatabase(\"sqlite\", \"/no/such/folder/x.db\") is an integer\n\
         put openDatabase(\"sqlite\", \":memory:\", \"extensions\")\n\
         closeDatabase d\n\
         put \"[\" & openDatabases() & \"]\"")
    .unwrap();
    assert_eq!(
        said,
        [
            "true",
            "SQLITE t true",
            "revdberr,invalid database type",
            "false",
            "revdberr,SQLite extensions can't be loaded",
            "[]"
        ]
    );
}

#[test]
fn db_1_a_number_that_is_not_open_is_an_error() {
    for (script, why) in [
        (
            "closeDatabase d\nput dataFromQuery(,,d,\"select 1\")",
            "connection",
        ),
        ("closeDatabase d\nexecuteSQL d, \"select 1\"", "connection"),
        ("put numberOfRecords(99)", "cursor"),
        // Closing a database closes its cursors.
        (
            "put queryDatabase(d,\"select 1\") into c\ncloseDatabase d\nput currentRecord(c)",
            "cursor",
        ),
        // A closed number isn't given again.
        (
            "closeDatabase d\nput openDatabase(\"sqlite\",\":memory:\") into e\ncloseDatabase d",
            "connection",
        ),
    ] {
        assert_eq!(
            run(script),
            Err(format!("revdberr,invalid {why} id")),
            "{script}"
        );
    }
}

#[test]
fn db_1_needs_leave_to_use_files() {
    let said = run("set the userLevel to 5\nput openDatabase(\"sqlite\", \":memory:\")");
    assert!(said.is_err(), "{said:?}");
}

#[test]
fn db_2_running_sql_says_how_many_records_changed() {
    let said = run("executeSQL d, \"update t set num = 1\"\n\
         put the result\n\
         executeSQL d, \"create table u (a)\"\n\
         put the result\n\
         executeSQL d, \"insert into u values (1); insert into u values (2)\"\n\
         put the result\n\
         executeSQL d, \"insert into nope values (1)\"\n\
         put the result\n\
         put dataFromQuery(,,d,\"select nope from t\")\n\
         put queryDatabase(d,\"select nope\") is an integer")
    .unwrap();
    assert_eq!(
        said,
        [
            "3",
            "0",
            "2",
            "no such table: nope",
            "revdberr,Database Error: no such column: nope",
            "false"
        ]
    );
}

#[test]
fn db_2_transactions() {
    let said = run("executeSQL d, \"begin transaction\"\n\
         executeSQL d, \"delete from t\"\n\
         rollBackDatabase d\n\
         put dataFromQuery(,,d,\"select count(*) from t\")\n\
         executeSQL d, \"begin transaction\"\n\
         executeSQL d, \"delete from t where id > 1\"\n\
         commitDatabase d\n\
         commitDatabase d\n\
         put dataFromQuery(,,d,\"select count(*) from t\")")
    .unwrap();
    assert_eq!(said, ["3", "1"]);
}

#[test]
fn db_3_values_come_from_variables_by_name() {
    let said = run("put \"it's\" into a\n\
         put 5 into b[\"x y\"]\n\
         executeSQL d, \"insert into t (name, num, data) values (:1, :2, :1)\", \"a\", \"b[x y]\"\n\
         put dataFromQuery(comma,,d,\"select name, num, data from t where id = 4\")\n\
         put \"Two\" into v[1]\n\
         put 7 into v[2]\n\
         put dataFromQuery(,,d,\"select id from t where name = :1 and num = :2\", \"v\")\n\
         put empty into e\n\
         executeSQL d, \"insert into t (name, data) values (:1, :2)\", \"e\", \"notSet\"\n\
         put dataFromQuery(comma,,d,\"select typeof(name), typeof(data) from t where id = 5\")")
    .unwrap();
    assert_eq!(said, ["it's,5.0,it's", "2", "text,null"]);
}

#[test]
fn db_3_binary_data_is_marked() {
    let said = run("put numToByte(0) & numToByte(200) & \"x\" into a\n\
         executeSQL d, \"insert into t (data) values (:1)\", \"*ba\"\n\
         put a into v[\"*b1\"]\n\
         executeSQL d, \"insert into t (data) values (:1)\", \"v\"\n\
         put dataFromQuery(comma,,d,\"select typeof(data), hex(data) from t where id > 3\")\n\
         put dataFromQuery(,,d,\"select data from t where id = 4\") is a")
    .unwrap();
    assert_eq!(said, ["blob,00C878\nblob,00C878", "true"]);
}

#[test]
fn db_4_going_through_a_cursor() {
    let said = run("put queryDatabase(d, \"select id, name, num from t order by id\") into c\n\
         put numberOfRecords(c) && databaseColumnCount(c) && databaseColumnNames(c) && databaseColumnTypes(c)\n\
         put databaseColumnNamed(c, \"NAME\") && databaseColumnNumbered(c, 3) && currentRecord(c) && queryIsAtStart(c)\n\
         repeat until queryIsAtEnd(c)\n\
         put databaseColumnNumbered(c, 1) && databaseColumnIsNull(c, 2) after rows\n\
         put \"/\" after rows\n\
         moveToNextRecord c\n\
         end repeat\n\
         put rows && the result && currentRecord(c)\n\
         moveToFirstRecord c\n\
         put the result && queryIsAtEnd(c)\n\
         moveToPreviousRecord c\n\
         put the result\n\
         moveToLastRecord c\n\
         put the result && queryIsAtEnd(c)\n\
         put databaseColumnNamed(c, \"zip\")\n\
         put databaseColumnNumbered(c, 9)\n\
         put (databaseCursors(d) is c) && (databaseID(c) is d)\n\
         closeCursor c\n\
         put queryDatabase(d, \"select * from t where id = 99\") into c\n\
         put numberOfRecords(c) && queryIsAtEnd(c) && \"[\" & databaseColumnNamed(c, \"name\") & \"]\"")
    .unwrap();
    assert_eq!(
        said,
        [
            "3 3 id,name,num INTEGER,STRING,FLOAT",
            "O'Hara 2.5 0 True",
            "1 False/2 False/3 True/ False 2",
            "True False",
            "False",
            "True True",
            "revdberr,invalid column name",
            "revdberr,invalid column number",
            "true true",
            "0 True []"
        ]
    );
}

#[test]
fn db_5_values_come_back_as_in_openxtalk() {
    let said = run("put dataFromQuery(comma,,d,\"select 1e20, 0.1, 1/3.0, 1e-7, 100.0, 123456789012345678, -2.5\")\n\
         put dataFromQuery(,,d,\"select * from t where id = 99\") is empty\n\
         put textEncode(\"é€\", \"UTF-8\") into a\n\
         executeSQL d, \"insert into t (name) values (:1)\", \"a\"\n\
         put dataFromQuery(,,d,\"select name from t where id = 4\") into b\n\
         put the number of bytes in b && textDecode(b, \"UTF-8\")\n\
         put dataFromQuery(,,d,\"select typeof(name) from t where id = 4\")\n\
         put \"é\" into a\n\
         put dataFromQuery(,,d,\"select hex(:1)\", \"a\")")
    .unwrap();
    assert_eq!(
        said,
        [
            "1.0e+20,0.1,0.333333333333333,1.0e-07,100.0,123456789012345678,-2.5",
            "true",
            "5 é€",
            "text",
            "C3A9"
        ]
    );
}

#[test]
fn fgn_1_openxtalk_s_names_are_synonyms() {
    let said = run("revExecuteSQL d, \"delete from t where id = 1\"\n\
         put the result && revDataFromQuery(,,d,\"select count(*) from t\")")
    .unwrap();
    assert_eq!(said, ["1 2"]);
    // A script's own handler of the same name wins.
    let said =
        run("put databaseType(d)\nfunction databaseType x\nreturn \"mine\"\nend databaseType");
    assert_eq!(said.unwrap(), ["mine"]);
}

#[test]
fn fgn_1_a_host_without_the_library_says_so() {
    struct Bare;
    impl Host for Bare {
        fn message(&mut self, _: &str) {}
    }
    let mut interp = Interpreter::new();
    xt_database::register(&mut interp);
    let err = interp.run_source("put openDatabase(\"sqlite\", \"x\")", &mut Bare);
    let why = "openDatabase: this program has no database library";
    assert_eq!(err.unwrap_err().message, why);
}

/// FGN-1: as in the native app, where the call goes to another program and
/// the answer comes back later.
#[test]
fn fgn_1_the_script_waits_when_the_answer_comes_later() {
    #[derive(Default)]
    struct Far {
        said: Vec<String>,
        asked: Vec<ForeignCall>,
    }
    impl Host for Far {
        fn message(&mut self, text: &str) {
            self.said.push(text.to_string());
        }
        fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
            self.asked.push(call.clone());
            Pending::Later
        }
    }
    let mut interp = Interpreter::new();
    xt_database::register(&mut interp);
    let mut host = Far::default();
    let script = "put openDatabase(\"sqlite\", \":memory:\") into d\n\
         put 4 into n\n\
         executeSQL d, \"create table t as select :1 as a\", \"n\"\n\
         put the result into r\n\
         put r && dataFromQuery(,,d,\"select a from t\") && \"done\"\n\
         try\n\
         closeDatabase 99\n\
         catch e\n\
         put e\n\
         end try";
    interp.load(script).unwrap();
    let mut databases = Databases::default();
    let mut answered = 0;
    while let Status::Waiting = interp.run(&mut host).unwrap() {
        let answer = databases.call(&host.asked[answered]);
        interp.reply(HostReply::Foreign(answer)).unwrap();
        answered += 1;
    }
    assert_eq!(answered, 4);
    // The variable's value crossed over, not its name.
    assert_eq!(host.asked[1].args[2].text(), "4");
    assert_eq!(host.said, ["0 4 done", "revdberr,invalid connection id"]);
}
