//! The data grid, a stand-in for LiveCode's, forms first (DGR-1 to DGR-6).

use super::*;

/// A stack with a grid as the importer leaves one: a row template in a
/// stack of its own, and a grid of 100 by 90 with three records, whose rows
/// are 30 high. A row says when it is filled.
const GRID: &str = r#"create stack "Templates"
go stack "Templates"
create group "Row"
set the lockLoc of group "Row" to true
set the rect of group "Row" to 0,0,80,30
create graphic "Background" in group "Row"
set the rect of graphic "Background" to 0,0,80,30
create field "Name" in group "Row"
set the rect of field "Name" to 5,5,70,25
set the script of group "Row" to "on FillInData pRecord" & return & "global gFilled" & return & "put pRecord[" & quote & "name" & quote & "] & space after gFilled" & return & "put pRecord[" & quote & "name" & quote & "] into field 1 of me" & return & "end FillInData" & return & "on LayoutControl pRect" & return & "set the rect of graphic 1 of me to pRect" & return & "end LayoutControl" & return & "command tell" & return & "put the dgIndex of me && the dgLine of me" & return & "end tell"
put the long id of group "Row" into tRow
create stack "Main"
go stack "Main"
create dataGrid "G"
put the long id of it into g
set the rect of g to 10,10,110,100
create group "dgListMask" in g
create group "dgList" in group "dgListMask" of g
repeat with i = 1 to 3
  put "r" & i into tData[i]["name"]
end repeat
put "form" into tProps["style"]
put tRow into tProps["row template"]
put "1,2,3" into tCache["sequencing"]
put tData into tCache["data"]
set the customProperties["dgProps"] of g to tProps
set the customProperties["dgCache"] of g to tCache
global gFilled
"#;

fn grid(script: &str) -> Vec<String> {
    run(&format!("{GRID}{script}"))
}

#[test]
fn dgr_3_rows_are_made_for_what_is_in_view() {
    let out = grid(
        r#"repeat with i = 4 to 500
  put "r" & i into tData[i]["name"]
end repeat
set the dgData of g to tData
put the dgNumberOfRecords of g && the dgVisibleLines of g && the dgFormattedHeight of g
put the number of groups of group "dgList" of group "dgListMask" of g < 8
put gFilled
set the dgVScroll of g to 3000
put the dgVisibleLines of g && field 1 of the dgDataControlOfLine[101] of g
put the dgRectOfLine[101] of g
put the number of groups of group "dgList" of group "dgListMask" of g < 8"#,
    );
    assert_eq!(out[0], "500 1,3 15000");
    assert_eq!(out[1], "true");
    assert_eq!(out[2].trim(), "r1 r2 r3");
    assert_eq!(out[3], "101,103 r101");
    assert_eq!(out[4], "10,10,95,40");
    assert_eq!(out[5], "true");
}

#[test]
fn dgr_2_records_are_read_changed_added_and_deleted() {
    let out = grid(
        r#"send "ResetList" to g
put the dgDataOfLine[2] of g into tRecord
put tRecord["name"]
dispatch "SetDataOfLine" to g with 2, "name", "new"
dispatch function "GetDataOfLine" to g with 2, "name"
put the result
put field 1 of the dgDataControlOfLine[2] of g
send "RefreshLine 2" to g
put field 1 of the dgDataControlOfLine[2] of g
put "added" into tNew["name"]
dispatch "AddData" to g with tNew, 1
put the result && the dgIndexes of g
dispatch "DeleteLine" to g with 2
put the dgIndexes of g && the dgNumberOfLines of g
dispatch function "FindIndex" to g with "name", "r3"
put the result
set the dgData of g to empty
put the dgNumberOfRecords of g"#,
    );
    let expected = ["r2", "new", "r2", "new", "4 4,1,2,3", "4,2,3 3", "3", "0"];
    assert_eq!(out, expected);
}

#[test]
fn dgr_4_a_row_knows_its_index_and_line() {
    let out = grid(
        r#"send "ResetList" to g
dispatch "DeleteLine" to g with 1
send "tell" to field 1 of the dgDataControlOfLine[2] of g
put the short name of the dgControl of field 1 of the dgDataControlOfLine[2] of g"#,
    );
    assert_eq!(out, ["3 2", "G"]);
}

// As OXT-Beyond did with a copy of a maintainer's stack (2027-01-01).
#[test]
fn dgr_7_choosing_a_line_from_a_script_shows_it_and_sends_nothing() {
    let out = grid(
        r#"set the script of g to "on selectionChanged pNow, pWas" & return & "put" && quote & "chosen" & quote && "&& pNow && pWas" & return & "end selectionChanged"
repeat with i = 4 to 20
  put "r" & i into tData[i]["name"]
end repeat
set the dgData of g to tData
set the dgHilitedLines of g to 10
put the dgHilitedLine of g && the dgVScroll of g
set the dgHilitedLines of g to 1
put the dgHilitedIndexes of g && the dgVScroll of g
send "mouseDown 1" to field 1 of the dgDataControlOfLine[2] of g
put the dgHilitedLines of g"#,
    );
    assert_eq!(out, ["10 210", "1 0", "chosen 2 1", "2"]);
}

#[test]
fn dgr_6_a_row_scrolled_back_to_is_not_filled_again() {
    let out = grid(
        r#"repeat with i = 4 to 5
  put "r" & i into tData[i]["name"]
end repeat
set the dgData of g to tData
put empty into gFilled
set the dgVScroll of g to 30
put gFilled
put empty into gFilled
set the dgVScroll of g to 0
put gFilled & "."
dispatch "SetDataOfIndex" to g with 4, "name", "other"
set the dgVScroll of g to 30
put gFilled"#,
    );
    assert_eq!(out[0].trim(), "r4");
    assert_eq!(out[1], ".");
    assert_eq!(out[2].trim(), "other");
}

// SCL-4: its settings are the real scrollbars of the group that scrolls.
#[test]
fn dgr_8_the_scrollbars_follow_the_settings() {
    let out = grid(
        r#"send "ResetList" to g
put the long id of group "dgListMask" of g into m
put the vScrollbar of m && the hScrollbar of m && the scrollbarWidth of m
set the dgProp["show vscrollbar"] of g to false
put the vScrollbar of m && the scrollbarWidth of m && the width of group "dgList" of m
set the dgVScroll of g to 20
put the vScroll of m"#,
    );
    assert_eq!(out, ["true false 15", "false 0 100", "0"]);
}

// The sorted keys, observed in OXT-Beyond with a maintainer's form (2027-01-01).
#[test]
fn dgr_9_records_as_text() {
    let out = grid(
        r#"put "b" into tData[1]["age"]
set the dgData of g to tData
put the dgText of g
put the dgText[true] of g
set the dgText[true] of g to "name" & tab & "age" & return & "Ann" & tab & "7"
put the dgNumberOfLines of g && field 1 of the dgDataControlOfLine[1] of g
dispatch "AddLine" to g with "Bob" & tab & "8", "name" & return & "age", 1
put the result && the dgText of g"#,
    );
    let expected = [
        "b\tr1\n\tr2\n\tr3",
        "age\tname\nb\tr1\n\tr2\n\tr3",
        "1 Ann",
        "2 8\tBob\n7\tAnn",
    ];
    assert_eq!(out, expected);
}

// A row's script asks which of its steps is under the pointer.
#[test]
fn win_59_control_at_loc_names_a_part_inside_a_grid() {
    let out = grid(
        r#"send "ResetList" to g
put field 1 of the dgDataControlOfLine[2] of g into tText
put the long id of field 1 of the dgDataControlOfLine[2] of g into f
put controlAtLoc(the loc of f) into c
put word 1 to 2 of c && the name of c && text of c"#,
    );
    assert_eq!(out.last().unwrap(), "control id field \"Name\" r2");
}

#[test]
fn dgr_1_a_new_grid_holds_records_before_it_has_a_template() {
    let out = run(r#"create dataGrid "G"
put "Ada" into t[1]["name"]
put "Bob" into t[2]["name"]
set the dgData of dataGrid "G" to t
dispatch "ResetList" to dataGrid "G"
put the dgNumberOfLines of dataGrid "G" && the dgText of dataGrid "G""#);
    assert_eq!(out, ["2 Ada\nBob"]);
}

/// A table of three columns and three records.
const TABLE: &str = r#"create dataGrid "T"
put the long id of it into g
set the rect of g to 20,20,420,260
set the dgProp["style"] of g to "table"
set the dgText[true] of g to "Name" & tab & "Age" & tab & "City" & return & "Cy" & tab & "5" & tab & "Oslo" & return & "ann" & tab & "34" & tab & "Lima" & return & "Bob" & tab & "27" & tab & "Rome"
put the long id of group "dgList" of group "dgListMask" of g into l
"#;

const NAMES: &str = r#"
function names g
  repeat with i = 1 to the dgNumberOfLines of g
    get the dgDataOfLine[i] of g
    put it["Name"] & space after t
  end repeat
  return t
end names
"#;

fn table(script: &str) -> Vec<String> {
    run(&format!("{NAMES}{TABLE}{script}"))
}

#[test]
fn dgr_10_a_table_has_a_header_and_a_field_for_each_column() {
    let out = table(
        r#"put field "City" of the dgDataControlOfLine[2] of g && the rect of field "City" of the dgDataControlOfLine[2] of g
put field "Age" of group "xtHeader" of g && the rect of field "Age" of group "xtHeader" of g
set the dgColumnWidth["Age"] of g to 60
set the dgColumnLabel["Age"] of g to "Years"
set the dgColumnAlignment["Age"] of g to "right"
put field "Age" of group "xtHeader" of g && the rect of field "Age" of group "xtHeader" of g && the textAlign of field "Age" of the dgDataControlOfLine[1] of g
set the dgColumnVisible["Name"] of g to false
put the left of field "Age" of the dgDataControlOfLine[1] of g && the dgFormattedWidth of g && line 2 of the dgText of g
set the dgColumnWidth["Age"] of g to 5
put the dgColumnWidth["Age"] of g"#,
    );
    assert_eq!(
        out,
        [
            "Lima 220,60,320,81",
            "Age 120,20,220,39",
            "Years 120,20,180,39 right",
            "20 160 ann\t34\tLima",
            "40",
        ]
    );
}

/// As a table sorts in OXT-Beyond (run 2027-01-01).
#[test]
fn dgr_11_a_table_sorts_and_the_choice_follows() {
    let out = table(
        r#"set the dgHilitedLine of g to 2
set the dgProp["sort by column"] of g to "Name"
put names(g) & the dgHilitedLine of g && field "Name" of group "xtHeader" of g
set the dgColumnSortDirection["Name"] of g to "descending"
put names(g)
set the dgColumnSortType["Age"] of g to "numeric"
dispatch "SortByColumn" to g with "Age"
put names(g)
put "x" into r["Name"]
put "9" into r["Age"]
dispatch "AddData" to g with r
put names(g)
dispatch "SortDataByKey" to g with "Name", "text", "ascending", false
put names(g) & the dgProp["sort by column"] of g
send "mouseDown 1" to field "City" of group "xtHeader" of g
put names(g)"#,
    );
    assert_eq!(
        out,
        [
            "ann Bob Cy 1 Name \u{25B4}",
            "Cy Bob ann ",
            "Cy Bob ann ",
            "Cy Bob ann x ",
            "ann Bob Cy x Age",
            "x ann Cy Bob ",
        ]
    );
}

#[test]
fn dgr_12_a_column_can_have_a_template_of_its_own() {
    let out = run(&format!(
        r#"create stack "Templates"
go stack "Templates"
create group "Row"
create button "Age" in group "Row"
set the script of button "Age" of group "Row" to "on FillInData pValue" & return & "set the label of me to pValue && the dgColumn of me" & return & "end FillInData"
put the long id of group "Row" into tRow
create stack "Main"
go stack "Main"
{TABLE}
set the dgProp["row template"] of g to tRow
put the label of button "Age" of the dgDataControlOfLine[2] of g && field "Name" of the dgDataControlOfLine[2] of g"#
    ));
    assert_eq!(out, ["34 Age ann"]);
}

#[test]
fn dgr_10_only_rows_in_view_are_made_for_a_table() {
    let out = table(
        r#"repeat with i = 1 to 5000
  put "n" & i & tab & i & return after t
end repeat
set the dgText of g to t
put the number of groups of l < 16
set the dgVScroll of g to 21000
put field "Name" of the dgDataControlOfLine[1001] of g
put the number of groups of l < 16"#,
    );
    assert_eq!(out, ["true", "n1001", "true"]);
}

// The names stand apart from the rows, and can be read on any color.
#[test]
fn dgr_15_the_header_has_a_look_of_its_own() {
    let out = table(
        r#"put the long id of group "xtHeader" of g into h
put the backgroundColor of graphic "xtBand" of h && the rect of graphic "xtRule" of h && (the textColor of field 1 of h is empty)
set the dgProp["header background color"] of g to "20,30,60"
put the textColor of field 1 of h
set the dgProp["header background color"] of g to "250,240,200"
put the textColor of field 1 of h"#,
    );
    assert_eq!(out, ["#80808059 20,38,420,39 true", "white", "black"]);
}

#[test]
fn dgr_13_a_columns_edge_is_dragged_within_its_limits() {
    let out = table(
        r#"set the dgColumnMaxWidth["Name"] of g to 150
put the rect of graphic "xtGrip Name" of group "xtHeader" of g
dispatch "xtDragEdge" to graphic "xtGrip Name" of group "xtHeader" of g with "Name", 90
put the dgColumnWidth["Name"] of g && the left of field "Age" of the dgDataControlOfLine[1] of g
dispatch "xtDragEdge" to graphic "xtGrip Name" of group "xtHeader" of g with "Name", 900
put the dgColumnWidth["Name"] of g
set the dgColumnIsResizable["Age"] of g to false
set the dgColumnLabel["Age"] of g to "A"
put the visible of graphic "xtGrip Age" of group "xtHeader" of g"#,
    );
    assert_eq!(out, ["116,20,123,39", "70 90", "150", "false"]);
}

#[test]
fn dgr_14_a_cell_is_edited_in_a_field_over_it() {
    let out = table(
        r#"set the script of g to "on CloseFieldEditor pField" & return & "put the text of pField && the dgIndex of the target && the dgColumn of the target" & return & "if the text of pField is 99 then return" && quote & "cancel" & quote & return & "end CloseFieldEditor" & return & "on ExitFieldEditor" & return & "put" && quote & "exit" & quote & return & "end ExitFieldEditor"
set the dgColumnIsEditable["City"] of g to false
dispatch "EditCell" to g with "Name", 2
put the rect of field "DataGridFieldEditor" of g && the selectedText
set the text of field "DataGridFieldEditor" of g to "Anna"
send "tabKey" to field "DataGridFieldEditor" of g
put the text of field "DataGridFieldEditor" of g && field "Name" of the dgDataControlOfLine[2] of g
set the text of field "DataGridFieldEditor" of g to 99
send "returnInField" to field "DataGridFieldEditor" of g
put line 2 of the dgText of g && there is a field "DataGridFieldEditor" of g
dispatch "EditCell" to g with "Age", 2
send "tabKey" to field "DataGridFieldEditor" of g
put the text of field "DataGridFieldEditor" of g
send "escapeKey" to field "DataGridFieldEditor" of g
put there is a field "DataGridFieldEditor" of g
send "mouseDoubleUp 1" to field "City" of the dgDataControlOfLine[1] of g
put there is a field "DataGridFieldEditor" of g
send "mouseDoubleUp 1" to field "Age" of the dgDataControlOfLine[1] of g
put the text of field "DataGridFieldEditor" of g"#,
    );
    assert_eq!(
        out,
        [
            "20,60,120,81 ann",
            "Anna 2 Name",
            "34 Anna",
            "99 2 Age",
            "Anna\t34\tLima false",
            "exit",
            "Bob",
            "exit",
            "false",
            "false",
            "5",
        ]
    );
}

// The card hears of a line chosen in a grid on it, and not of a caret moved
// in a field of a row (found with the Tour's card, 2027-01-01).
#[test]
fn dgr_7_a_grids_selection_changed_goes_on_to_the_card() {
    let out = grid(
        r#"send "ResetList" to g
set the script of this card to "on selectionChanged" & return & "put the name of the target && the dgHilitedLine of the target" & return & "end selectionChanged"
set the dgHilitedLine of g to 2
send "selectionChanged" to g
send "selectionChanged" to field 1 of the dgDataControlOfLine[1] of g"#,
    );
    assert_eq!(out, [r#"dataGrid "G" 2"#]);
}

// A cell shows a change that `is not` doesn't see: of case, or of how a
// number is written.
#[test]
fn dgr_10_a_cell_shows_every_change_of_its_text() {
    let out = table(
        r#"dispatch "SetDataOfLine" to g with 1, "Name", "3.00"
send "RefreshLine 1" to g
put field "Name" of the dgDataControlOfLine[1] of g
dispatch "SetDataOfLine" to g with 1, "Name", "3"
send "RefreshLine 1" to g
put field "Name" of the dgDataControlOfLine[1] of g
dispatch "SetDataOfLine" to g with 1, "Name", "ada"
send "RefreshLine 1" to g
dispatch "SetDataOfLine" to g with 1, "Name", "Ada"
send "RefreshLine 1" to g
put field "Name" of the dgDataControlOfLine[1] of g"#,
    );
    assert_eq!(out, ["3.00", "3", "Ada"]);
}

/// Forty records, whose rows are 30, 50, or 35 high by turns, in a grid 90
/// high; the template is 30.
const VARIED: &str = r#"repeat with i = 1 to 40
  put item (i mod 3 + 1) of "35,30,50" into tData[i]["high"]
  put "r" & i into tData[i]["name"]
end repeat
set the lockLoc of tRow to false
set the margins of tRow to 0
set the script of tRow to "on FillInData pRecord" & return & "set the high of me to pRecord[" & quote & "high" & quote & "]" & return & "put pRecord[" & quote & "name" & quote & "] into field 1 of me" & return & "end FillInData" & return & "on LayoutControl pRect" & return & "put item 2 of pRect + the high of me into item 4 of pRect" & return & "set the rect of graphic 1 of me to pRect" & return & "end LayoutControl"
set the dgProp["fixed row height"] of g to false
set the dgData of g to tData
"#;

#[test]
fn dgr_16_rows_of_a_form_may_differ_in_height() {
    let out = grid(&format!(
        r#"{VARIED}put the dgRectOfLine[1] of g
put the dgRectOfLine[2] of g
put the rect of the dgDataControlOfLine[2] of g
put the dgRectOfLine[3] of g
put the dgVisibleLines of g
set the dgVScroll of g to 70
put the dgVisibleLines of g && the dgRectOfLine[3] of g
put the dgFormattedHeight of g
set the dgVScroll of g to 9999
put the dgVScroll of g && the dgVisibleLines of g && the dgRectOfLine[40] of g
ScrollLineIntoView 7"#
    )
    .replace("ScrollLineIntoView 7", "send \"ScrollLineIntoView 7\" to g\nput the dgVScroll of g && field 1 of the dgDataControlOfLine[7] of g"));
    assert_eq!(
        out,
        [
            "10,10,95,40",
            "10,40,95,90",
            "10,40,95,90",
            "10,90,95,125",
            "1,3",
            "2,5 10,20,95,55",
            "1525",
            "1435 38,40 10,70,95,100",
            "230 r7",
        ]
    );
}

#[test]
fn dgr_16_a_row_that_grows_moves_the_ones_under_it() {
    let out = grid(&format!(
        r#"{VARIED}put the dgFormattedHeight of g into tBefore
dispatch "SetDataOfLine" to g with 1, "high", 60
send "RefreshLine 1" to g
put the dgFormattedHeight of g - tBefore && the top of the dgDataControlOfLine[2] of g
-- Of one out of view too.
dispatch "SetDataOfLine" to g with 30, "high", 135
put the dgFormattedHeight of g - tBefore
dispatch "DeleteLine" to g with 1
put the dgFormattedHeight of g - tBefore && field 1 of the dgDataControlOfLine[1] of g && the top of the dgDataControlOfLine[1] of g"#
    ));
    assert_eq!(out, ["30 70", "130", "70 r2 10"]);
}

// Coming up on rows never seen, which turn out higher than was thought, the
// ones in view stay where they are.
#[test]
fn dgr_16_scrolling_up_does_not_jump() {
    let out = grid(&format!(
        r#"{VARIED}set the dgVScroll of g to 600
put item 1 of the dgVisibleLines of g into tLine
put item 2 of the dgRectOfLine[tLine + 1] of g into tPlace
set the dgVScroll of g to the dgVScroll of g - 30
put abs(item 2 of the dgRectOfLine[tLine + 1] of g - tPlace - 30) <= 1"#
    ));
    assert_eq!(out, ["true"]);
}

#[test]
fn the_objects_menu_edits_a_forms_row_template() {
    // DGR-18: the items are for data grids alone; a table of plain columns
    // has no template to edit, so that one is gray.
    let out = run("create group \"Plain\"
create dataGrid \"Table\"
set the dgProp[\"style\"] of it to \"table\"
create dataGrid \"Form\"
put the long id of it into g
put the short name of this stack into tWas
create invisible stack \"Rows\"
set the defaultStack to \"Rows\"
create group \"Row\"
put the long id of it into tRow
set the lockLoc of tRow to true
set the rect of tRow to 0,0,100,20
set the defaultStack to tWas
put \"a\" into tData[1][\"k\"]
put \"b\" into tData[2][\"k\"]
set the dgProp[\"row template\"] of g to tRow
set the dgData of g to tData
choose pointer tool
repeat for each item tName in \"Plain,Table,Form\"
  select group tName
  xtObjectMenu
  put the text of button \"Items\" of stack \"Object Menu\" into tItems
  filter lines of tItems with \"*Row*\"
  put tName & colon && (replaceText(tItems, return, comma))
end repeat
set the height of tRow to 30
xtPickObjectMenu \"Refresh Rows\"
put the dgFormattedHeight of g
xtPickObjectMenu \"Edit Row Template\"
put the short name of the topStack && the short name of the selectedObject");
    assert_eq!(
        out,
        [
            "Plain: ",
            "Table: (Edit Row Template,Refresh Rows",
            "Form: Edit Row Template,Refresh Rows",
            "60",
            "Rows Row"
        ]
    );
}

#[test]
fn the_inspector_sets_a_grid_up() {
    // DGR-19: a grid's settings are rows of the Inspector, with what the
    // grid does where nothing was set; a table's have those of the column
    // chosen in the row "column", which sets nothing in the grid.
    let out = run("create dataGrid \"T\"
put the long id of it into g
set the dgProp[\"style\"] of g to \"table\"
set the dgText[true] of g to \"Name\" & tab & \"Price\" & return & \"Cherry\" & tab & \"3\" & return & \"Apple\" & tab & \"1\"
choose pointer tool
select group \"T\"
xtShowInspector
function rowOf pName
  repeat with i = 1 to 60
    if the text of field (\"n\" & i) of stack \"Inspector\" is pName then return the long id of control (\"v\" & i) of stack \"Inspector\"
  end repeat
end rowOf
repeat for each item tName in \"style,columns,show header,row height,records,column,   width,   sort type\"
  put tName & colon && the cValue of rowOf(tName) && the cKind of rowOf(tName)
end repeat
put the toolTip of field \"n4\" of stack \"Inspector\"
xtInspectorSet rowOf(\"column\"), \"Price\"
xtInspectorSet rowOf(\"   width\"), 60
xtInspectorSet rowOf(\"   sort type\"), \"numeric\"
xtInspectorSet rowOf(\"sort by column\"), \"Price\"
put the label of rowOf(\"sort by column\") && line 1 of the text of rowOf(\"sort by column\") && the label of rowOf(\"row color\")
xtInspectorSet rowOf(\"sort by column\"), \"(none)\"
put the dgProp[\"sort by column\"] of g is empty
xtInspectorSet rowOf(\"show header\"), false
put the dgColumnWidth[\"Name\"] of g && the dgColumnWidth[\"Price\"] of g && (the dgText of g is (\"Apple\" & tab & \"1\" & return & \"Cherry\" & tab & \"3\")) && the dgProp[\"show header\"] of g
put \"cColumn\" is among the lines of the customKeys of g
xtInspectorSet rowOf(\"style\"), \"form\"
put (rowOf(\"columns\") is empty) && the cValue of rowOf(\"fixed row height\") && the cValue of rowOf(\"alternate row colors\")
create group \"Plain\"
select group \"Plain\"
xtInspect
put rowOf(\"style\") is empty");
    assert_eq!(
        out,
        [
            "style: table menu",
            "columns: Name \u{2026} text",
            "show header: true check",
            "row height: 21 text",
            "records: 2 \u{2026} text",
            "column: Name menu",
            "   width: 100 text",
            "   sort type: text menu",
            "dgProp[\"style\"]",
            "Price (none) (none)",
            "true",
            "100 60 true false",
            "false",
            "true true false",
            "true"
        ]
    );
}

/// A table of eight letters, and a handler that says what was moved.
const LETTERS: &str = r#"create dataGrid "T"
put the long id of it into g
set the rect of g to 10,10,210,120
set the dgProp["style"] of g to "table"
set the dgText[true] of g to "N" & return & "a" & return & "b" & return & "c" & return & "d" & return & "e" & return & "f" & return & "g" & return & "h"
"#;

#[test]
fn dgr_20_a_row_is_dragged_by_its_handle() {
    let out = run(&format!(
        r#"{LETTERS}set the script of g to "on EditModeReorderCompleted a,b,c" & return & "put a,b,c" & return & "end EditModeReorderCompleted" & return & "on EditModeReorderStarted a,b" & return & "put" && quote & "started" & quote && "&& a,b" & return & "end EditModeReorderStarted"
set the dgHilitedLine of g to 1
set the dgProp["sort by column"] of g to "N"
put the dgEditMode of g
set the dgEditMode of g to true
put the dgEditMode of g && the number of buttons of g
put the long id of button 1 of g into h
put the dgDataControl of h is the dgDataControlOfLine[1] of g
dispatch "xtGrabRow" to h with the top of h + 5
dispatch "xtDragRow" to h with the top of h + 5 + 44
put replaceText(the dgText of g, return, "")
put replaceText(the dgText of g, return, "") && the dgHilitedLine of g
dispatch "xtDropRow" to h
put replaceText(the dgText of g, return, "") && the dgIndexes of g && the dgHilitedLine of g && "[" & the dgProp["sort by column"] of g & "]"
put "dropped where it was"
dispatch "xtGrabRow" to h with the top of h + 5
dispatch "xtDropRow" to h
set the dgEditMode of g to false
put the number of buttons of g"#
    ));
    assert_eq!(
        out,
        [
            "false",
            "true 5",
            "true",
            "started 1,1",
            "bcadefgh",
            "bcadefgh 3",
            "1,1,3",
            "bcadefgh 2,3,1,4,5,6,7,8 3 []",
            "dropped where it was",
            "started 1,3",
            "0"
        ]
    );
}

#[test]
fn dgr_20_a_script_chooses_the_handles() {
    // The row's script may leave one out, a setting may replace or remove
    // them, and rows of different heights have none, as in LiveCode.
    let out = grid(
        r#"set the script of tRow to the script of tRow & return & "on GetEditModeReorderControl" & return & "if the dgIndex of me is 2 then return empty" & return & "pass GetEditModeReorderControl" & return & "end GetEditModeReorderControl"
dispatch "ResetList" to g
set the height of g to 100
set the dgEditMode of g to true
put 0 into n
repeat with i = 1 to the number of buttons of g
  if the short name of button i of g is "dgReorder" and the visible of button i of g then put the dgIndex of button i of g & comma after tShown
end repeat
sort items of tShown
put tShown
set the dgEditMode of g to false
create graphic "Grip"
set the dgProp["edit mode reorder control"] of g to the long id of graphic "Grip"
set the dgEditMode of g to true
put there is a button "dgReorder" of g && there is a graphic "dgReorder" of g
set the dgEditMode of g to false
set the dgProp["edit mode reorder control"] of g to empty
set the dgEditMode of g to true
put there is a control "dgReorder" of g
set the dgEditMode of g to false
set the dgProp["fixed row height"] of g to false
set the dgEditMode of g to true
put the dgEditMode of g"#,
    );
    assert_eq!(out, [",1,3", "false true", "false", "false"]);
}

/// DGR-22: the control at the left of a row brings up the action control,
/// which deletes the record; the names are of LiveCode's dictionary.
#[test]
fn dgr_22_a_rows_action_control_deletes_it() {
    let out = grid(
        r#"dispatch "RefreshList" to g
put the left of the dgDataControlOfLine[1] of g into tLeft
set the dgEditMode of g to true
put (the left of the dgDataControlOfLine[1] of g > tLeft) && there is a button "dgAction" of g
put the long id of button "dgActionSelect" of g into h
put the dgIndex of h into i
put the dgNumberOfRecords of g into n
send "mouseUp 1" to h
put there is a button "dgAction" of g && (the dgIndex of button "dgAction" of g is i)
send "mouseUp 1" to h
put there is a button "dgAction" of g
send "mouseUp 1" to h
send "mouseUp 1" to button "dgAction" of g
put n - the dgNumberOfRecords of g && there is a button "dgAction" of g && (i is among the items of the dgIndexes of g)
set the dgEditMode of g to false
put (the left of the dgDataControlOfLine[1] of g is tLeft) && the number of buttons of g"#,
    );
    assert_eq!(
        out,
        [
            "true false",
            "true true",
            "false",
            "1 false false",
            "true 0"
        ]
    );
}

#[test]
fn dgr_22_a_script_chooses_the_action_controls() {
    let out = grid(
        r#"set the script of tRow to the script of tRow & return & "on GetEditModeActionSelectControl" & return & "if the dgIndex of me is 2 then return empty" & return & "pass GetEditModeActionSelectControl" & return & "end GetEditModeActionSelectControl" & return & "on EditModeActionControlClicked pTarget" & return & "put the short name of pTarget && the dgIndex of me" & return & "end EditModeActionControlClicked" & return & "on EditModeActionControlHidden" & return & "put" && quote & "hidden" & quote && "&& the dgIndex of me" & return & "end EditModeActionControlHidden"
dispatch "ResetList" to g
set the height of g to 100
set the dgEditMode of g to true
repeat with i = 1 to the number of buttons of g
  if the short name of button i of g is "dgActionSelect" and the visible of button i of g then put the dgIndex of button i of g & comma after tShown
end repeat
put the number of items of tShown && (2 is among the items of tShown)
dispatch "EditModeShowActionControlForIndex" to g with 3
send "mouseUp 1" to button "dgAction" of g
put there is a button "dgAction" of g
send "mouseDown 1" to g
put there is a button "dgAction" of g
set the dgEditMode of g to false
create graphic "Bin"
set the dgProp["edit mode action control"] of g to the long id of graphic "Bin"
set the dgEditMode of g to true
dispatch "EditModeShowActionControlForIndex" to g with 1
put there is a graphic "dgAction" of g
dispatch "EditModeHideActionControl" to g with true
put there is a graphic "dgAction" of g
set the dgProp["edit mode action control"] of g to empty
dispatch "EditModeShowActionControlForIndex" to g with 1
put there is a control "dgAction" of g
set the dgEditMode of g to false
set the dgProp["edit mode action select control"] of g to empty
set the dgEditMode of g to true
put there is a control "dgActionSelect" of g"#,
    );
    assert_eq!(
        out,
        [
            "2 false",
            "dgAction 3",
            "true",
            "hidden 3",
            "false",
            "true",
            "false",
            "false",
            "false"
        ]
    );
}

/// DGR-23: a row swiped sideways brings up a control, which deletes the
/// record; the names are of LiveCode's dictionary.
#[test]
fn dgr_23_a_row_is_swiped() {
    let out = grid(
        r#"dispatch "RefreshList" to g
put the script of group "dgList" of g is empty
set the dgProp["enable swipe"] of g to true
dispatch "RefreshList" to g
put the script of group "dgList" of g is empty
put the dgDataControlOfLine[2] of g into r
put the long id of group "dgList" of g into q
put the left of r into x
click at the loc of r
send "mouseDown 1" to r
dispatch "xtSwipeMove" to q with item 1 of the loc of r - 4, item 2 of the loc of r
put there is a button "dgAction" of g
dispatch "xtSwipeMove" to q with item 1 of the clickLoc - 20, item 2 of the clickLoc
put the left of r - x
dispatch "xtSwipeEnd" to q
put (the left of r is x) && there is a button "dgAction" of g
click at the loc of r
send "mouseDown 1" to r
dispatch "xtSwipeMove" to q with item 1 of the clickLoc - 50, item 2 of the clickLoc
dispatch "xtSwipeEnd" to q
put the left of r - x && the dgIndex of button "dgAction" of g
send "mouseDown 1" to g
put (the left of r is x) && there is a button "dgAction" of g
dispatch "RowSwipeShowControlForIndexAndSide" to g with 2, "left"
put the left of r - x && (the right of button "dgAction" of g is the left of r)
send "mouseUp 1" to button "dgAction" of g
put the dgIndexes of g && there is a button "dgAction" of g
put the left of the dgDataControlOfLine[2] of g is x
set the dgProp["enable swipe"] of g to false
dispatch "RefreshList" to g
put the script of group "dgList" of g is empty"#,
    );
    assert_eq!(
        out,
        [
            "true",
            "false",
            "false",
            "-20",
            "true false",
            "-72 2",
            "true false",
            "72 true",
            "1,3 false",
            "true",
            "true"
        ]
    );
}

#[test]
fn dgr_23_a_script_chooses_what_a_swipe_does() {
    let out = grid(
        r#"set the script of tRow to the script of tRow & return & "on RowSwipedLeft" & return & "put" && quote & "swiped" & quote && "&& the dgIndex of me" & return & "end RowSwipedLeft" & return & "on GetLeftSwipeControl" & return & "return empty" & return & "end GetLeftSwipeControl" & return & "on RowRightSwipeControlHidden" & return & "put" && quote & "hidden" & quote & return & "end RowRightSwipeControlHidden" & return & "on RowRightSwipeControlClicked pTarget" & return & "put the short name of pTarget" & return & "end RowRightSwipeControlClicked"
set the dgProp["enable swipe"] of g to true
dispatch "ResetList" to g
put the long id of group "dgList" of g into q
put the dgDataControlOfLine[1] of g into r
put the left of r into x
click at the loc of r
send "mouseDown 1" to r
dispatch "xtSwipeMove" to q with item 1 of the clickLoc + 50, item 2 of the clickLoc
put the left of r is x
click at the loc of r
send "mouseDown 1" to r
dispatch "xtSwipeMove" to q with item 1 of the clickLoc - 50, item 2 of the clickLoc
dispatch "xtSwipeEnd" to q
put (the left of r is x) && there is a button "dgAction" of g
dispatch "RowSwipeShowControlForIndexAndSide" to g with 1, "right"
send "mouseUp 1" to button "dgAction" of g
send "mouseDown 1" to g
set the dgEditMode of g to true
dispatch "RowSwipeShowControlForIndexAndSide" to g with 1, "right"
put there is a button "dgAction" of g"#,
    );
    assert_eq!(
        out,
        [
            "true",
            "swiped 1",
            "true false",
            "dgAction",
            "hidden",
            "false"
        ]
    );
}

#[test]
fn dgr_24_a_table_saved_without_columns_gets_them_from_a_script() {
    // As the importer leaves one: no columns, no records.
    let out = run(r#"create dataGrid "T"
put the long id of it into g
set the rect of g to 10,10,210,120
create group "dgListMask" in g
create group "dgList" in group "dgListMask" of g
put "table" into tProps["style"]
put "Data Grid" into tProps["control type"]
put "" into tProps["columns"]
set the customProperties["dgProps"] of g to tProps
dispatch "RefreshList" to g
put the dgNumberOfRecords of g && "[" & the dgText of g & "]"
set the dgProp["columns"] of g to "id" & return & "name"
set the dgText of g to "1" & tab & "Ann" & return & "2" & tab & "Bo"
put the dgNumberOfRecords of g && the text of field "name" of the dgDataControlOfLine[2] of g
put the text of field "name" of group "xtHeader" of g"#);
    assert_eq!(out, ["0 []", "2 Bo", "name"]);
}

#[test]
fn dgr_21_a_stack_drags_rows_itself() {
    // From the lists' examples of before edit mode: the script moves the
    // record, by SetLineOfIndex.
    let out = run(&format!(
        r#"{LETTERS}set the script of g to "on DragReorderDrop pIndex, pStart, pLine" & return & "put pIndex, pStart" & return & "SetLineOfIndex pIndex, 1" & return & "RefreshList" & return & "end DragReorderDrop"
set the dgTrackDragReorder[4] of g to true
put the dgTrackDragReorder[4] of g, the dgTrackDragReorder[3] of g
send "dragDrop" to the dgDataControlOfLine[2] of g
put replaceText(the dgText of g, return, "") && the dgIndexes of g
put the dgTrackDragReorder[4] of g"#
    ));
    assert_eq!(
        out,
        ["true,false", "4,4", "dabcefgh 4,1,2,3,5,6,7,8", "false"]
    );
}
