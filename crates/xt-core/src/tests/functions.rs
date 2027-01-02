//! Functions and commands from OpenXTalk that need nothing but the engine:
//! regular expressions, merge, digests, matrices, sets, and the lists of
//! names. The answers are OXT-Beyond 9.7.1's, observed 2026-12-25, unless a
//! comment says otherwise.
use super::*;

#[test]
fn match_text_and_match_chunk() {
    // REX-2
    let out = run(r#"put "a b.c" into tT
put matchText(tT, "b") && matchText(tT, "(a) (x)?(b)", v1, v2, v3)
put "[" & v1 & "|" & v2 & "|" & v3 & "]"
put matchChunk(tT, "(b)(.)", s1, e1, s2, e2) && s1 && e1 && s2 && e2
put matchText(tT, "(z)", v1) && v1
put matchText("ab", "(a)", v1, v2) && "[" & v1 & "|" & v2 & "]"
put matchChunk("ab", "()b", v1, v2) && v1 && v2
put matchText("ABC", "b") && matchText("ABC", "(?i)b")
put matchText("ab", "a") is strictly a boolean"#);
    assert_eq!(
        out,
        [
            "true true",
            "[a||b]",
            "true 3 3 4 4",
            "false a",
            "true [a|]",
            "true 2 1",
            "false true",
            "true"
        ]
    );
    assert!(run_err("put matchText(\"a\", \"(\")")
        .message
        .contains("a \")\" is missing"));
    assert!(run_err("put matchText(\"a\", \"(a)\", x[1])")
        .message
        .contains("variable names"));
}

#[test]
fn replace_text_and_filter_with_a_regular_expression() {
    // REX-3, REX-4: filter follows the caseSensitive; the other doesn't.
    let out = run(r#"put replaceText("colour or color", "colou?r", "culler")
put replaceText("aBc", "b", "x")
put "Apple,bob,Cab" into tL
filter items of tL matching regex "B"
put tL
put "Apple,bob,Cab" into tL
set the caseSensitive to true
filter items of tL with regex pattern "b"
put tL
put "one,,three" into tL
filter items of tL without regex pattern "^$"
put tL"#);
    assert_eq!(
        out,
        ["culler or culler", "aBc", "bob,Cab", "bob,Cab", "one,three"]
    );
}

#[test]
fn merge_fills_in_expressions_and_scripts() {
    // MRG-1
    let out = run(r#"put 3 into tA["x"]
put 7 into tA[1]
put merge("a[[1+1]]b<?put 3 into tZ; return tZ?>c") && tZ
put merge("[[tA[1]]] [[ 2 ]] [[1+1]] ]]")
put merge("a[[1+]]b x[[ [[empty]]|<?get 1?>|")
put merge("[[1/0]] [[noSuch(1)]] a<?return 1+?>c")
put merge("[[double(4)]]") && merge("") && merge("plain")
function double n
  return n * 2
end double"#);
    assert_eq!(
        out,
        [
            "a2b3c 3",
            "7 2 2 ]]",
            "a[[1+]]b x[[ ||",
            "[[1/0]] [[noSuch(1)]] a<?return 1+?>c",
            "8  plain"
        ]
    );
}

#[test]
fn numbers_rounded_and_angles_found() {
    // NUM-15
    let out = run("put statRound(2.5) && statRound(3.5) && statRound(-2.5)\n\
         put statRound(1.25,1) && statRound(-1.25,1) && statRound(0.125,2)\n\
         put statRound(25,-1) && statRound(35,-1) && statRound(12345,-2)\n\
         put asin(0.5) && acos(0.5) && atan2(1,2) && atan2(0,0)\n\
         put mean(1,2,6) && upper(\"a\u{e9}\") && lower(\"A\u{c9}\")");
    assert_eq!(out[0], "2 4 -2");
    assert_eq!(out[1], "1.3 -1.3 0.13");
    assert_eq!(out[2], "20 40 12300");
    assert_eq!(out[3], "0.5235987756 1.0471975512 0.463647609 0");
    assert_eq!(out[4], "3 A\u{c9} a\u{e9}");
    assert!(run_err("put asin(2)").message.contains("from -1 to 1"));
}

#[test]
fn round_takes_places() {
    // NUM-16: as in `round((60000000/tempoBPM), 0)` of a real stack.
    let out = run(
        "put round(3.14159,2) && round(1234,-2) && round(7.5,0) && round(2.5) && round(-2.5)\n\
         put the round of 3.7 && round(1.005,400)",
    );
    assert_eq!(out, ["3.14 1200 8 3 -3", "4 1.005"]);
    assert!(run_err("put round(1,2,3)").message.contains("argument"));
}

#[test]
fn an_empty_condition_counts_as_false() {
    // TOL-13: a global no script has set yet, as a Stop button reads one.
    let out = run("global tRunning\n\
         if tRunning then put \"yes\" else put \"no\"\n\
         put not tRunning\n\
         put tRunning or true\n\
         put true and tRunning\n\
         repeat while tRunning\n  put \"never\"\nend repeat");
    assert_eq!(out, ["no", "true", "true", "false"]);
    // Other text is still an error: a slip, not something not set.
    assert!(run_err("if \"maybe\" then put 1")
        .message
        .contains("true or false"));
}

#[test]
fn offsets_of_bytes_codepoints_and_codeunits() {
    // TXT-5: only bytes are counted from the skipped ones on.
    let out = run("put byteOffset(\"b\",\"abcb\",2) && byteOffset(\"B\",\"abcb\") && byteOffset(\"\",\"a\")\n\
         put codepointOffset(\"b\",\"abcb\",2) && codeunitOffset(\"B\",\"abcb\",2) && codepointOffset(\"b\",\"abcb\",1)\n\
         put numToCodepoint(128512) & \"b\" into t\n\
         put codeunitOffset(\"b\",t) && codepointOffset(\"b\",t) && codepointOffset(\"z\",t,9)");
    assert_eq!(out, ["2 0 0", "4 4 2", "3 2 0"]);
}

#[test]
fn matrices_and_vectors() {
    // ARR-20
    let out = run(
        "put 1 into m[1,1]\nput 2 into m[1,2]\nput 3 into m[2,1]\nput 4 into m[2,2]\n\
         put transpose(m) into t\nput matrixMultiply(m,m) into p\n\
         put t[1,2] && p[1,1] && p[1,2] && p[2,1] && p[2,2]\n\
         put extents(m)\n\
         put 3 into x[1]\nput 4 into x[2]\n\
         put vectorDotProduct(x,x) && extents(x)\n\
         put \"[\" & matrixMultiply(1,2) & extents(\"a\") & \"]\"",
    );
    assert_eq!(out, ["3 7 10 15 22", "1,2\n1,2", "25 1,2", "[]"]);
}

#[test]
fn sets_of_array_keys() {
    // ARR-21
    let start =
        "put 1 into a[\"a\"]\nput 2 into a[\"b\"]\nput 9 into b[\"b\"]\nput 8 into b[\"c\"]\n";
    let end = "\nput \"[\" & a[\"a\"] & \"|\" & a[\"b\"] & \"|\" & a[\"c\"] & \"]\"";
    for (command, want) in [
        ("union a with b", "[1|2|8]"),
        ("intersect a with b", "[|2|]"),
        ("difference a with b", "[1||]"),
        ("symmetric difference a with b", "[1||8]"),
        ("union a with \"text\"", "[1|2|]"),
        ("union a with b into c", "[1|2|]"),
    ] {
        assert_eq!(run(&format!("{start}{command}{end}")), [want], "{command}");
    }
    let nested = "put 1 into a[\"n\"][\"a\"]\nput 2 into a[\"n\"][\"b\"]\nput 3 into a[\"x\"]\n\
         put 9 into b[\"n\"][\"b\"]\nput 8 into b[\"n\"][\"c\"]\nput 7 into b[\"y\"]\n";
    let show = "\nput \"[\" & c[\"n\"][\"a\"] & c[\"n\"][\"b\"] & c[\"n\"][\"c\"] & \"|\" & c[\"x\"] & \"|\" & c[\"y\"] & \"]\"";
    for (command, want) in [
        ("union a with b recursively into c", "[128|3|7]"),
        ("union a with b into c", "[12|3|7]"),
        ("intersect a with b recursively into c", "[2||]"),
        ("intersect a with b into c", "[12||]"),
    ] {
        assert_eq!(
            run(&format!("{nested}{command}{show}")),
            [want],
            "{command}"
        );
    }
    // A handler of that name still works.
    let out = run("union 1, 2\non union x, y\n  put x + y\nend union");
    assert_eq!(out, ["3"]);
}

#[test]
fn digests_random_bytes_and_uuids() {
    // DIG-1, RND-1, RND-2
    let out = run(
        r#"put base64Encode(md5Digest("a")) && base64Encode(sha1Digest("a"))
put base64Encode(messageDigest("abc","sha-256"))
put the number of bytes of randomBytes(5) && the number of bytes of randomBytes(-1) && the number of bytes of randomBytes(200)
put randomBytes(16) is not randomBytes(16)
put uuid("sha1","6ba7b810-9dad-11d1-80b4-00c04fd430c8","x") && uuid("md5","6ba7b810-9dad-11d1-80b4-00c04fd430c8","x")
put matchText(uuid(),"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$")
put uuid() is not uuid("random")"#,
    );
    assert_eq!(
        out,
        [
            "DMF1ucDxtqgxw5niaXcmYQ== hvfkN/qlp/zhXR3cuerq6jd2Z7g=",
            "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0=",
            "5 0 200",
            "true",
            "05b16a01-46c6-5d96-bd6e-c6dfb4a1427a ec794efe-a384-31db-a0b6-ec8995bc6acc",
            "true",
            "true"
        ]
    );
    assert!(run_err("put messageDigest(\"a\",\"sha1\")")
        .message
        .contains("SHA-1"));
    assert!(run_err("put uuid(\"md5\",\"x\",\"y\")")
        .message
        .contains("isn't a UUID"));
    assert!(run_err("put uuid(1)").message.contains("not \"1\""));
}

#[test]
fn within_intersect_and_hilite() {
    // GEO-7, BTN-17
    let out = run("create button \"K\"\ncreate button \"L\"\n\
         set the rect of button \"K\" to 10,10,50,30\nset the rect of button \"L\" to 50,10,90,30\n\
         put within(button \"K\",\"30,20\") && within(button \"K\",\"10,10\") && within(button \"K\",\"50,30\") && within(button \"K\",\"49,29\")\n\
         put intersect(button \"K\",button \"L\")\n\
         set the left of button \"L\" to 49\nhide button \"L\"\n\
         put intersect(button \"K\",button \"L\") && within(the long id of button \"L\",\"60,20\")\n\
         hilite button \"K\"\nput the hilite of button \"K\"\nunhilite button \"K\"\nput the hilite of button \"K\"\n\
         hilite \"it\"\non hilite x\n  put x\nend hilite");
    assert_eq!(
        out,
        [
            "true true false true",
            "false",
            "true true",
            "true",
            "false",
            "it"
        ]
    );
}

#[test]
fn number_words_and_other_constants_give_way_to_variables() {
    // CST-2
    let out = run(
        "put zero && one + ten && scrollbarFactor && (endOfFile is eof) && (infinity > 5)\n\
         put 4 into three\nput three && up",
    );
    assert_eq!(out, ["0 11 65535 true true", "4 up"]);
}

#[test]
fn the_variables_of_a_handler_by_name() {
    // LST-2
    let out = run("global gTop\ntest 1, 2\n\
         on test pOne, pTwo\n  global gSeen\n  put 1 into tHere\n  put 2 into another\n\
         \x20 put the localNames\n  put line 4 of the variableNames\n  put \"gSeen\" is among the items of the globalNames\nend test");
    assert_eq!(
        out[0].lines().take(2).collect::<Vec<_>>(),
        ["pOne,pTwo", "another,tHere"]
    );
    assert_eq!(out[1..], ["gSeen", "true"]);
}

#[test]
fn the_name_lists_have_what_works() {
    // LST-1: words read by the parser or answered by the page too.
    let out = run("repeat for each item w in \"union,hilite,put,lock\"\n\
         if w is not among the lines of the commandNames then put w\nend repeat\n\
         repeat for each item w in \"date,result,target,textDecode,matchText,within,uuid,upper\"\n\
         if w is not among the lines of the functionNames then put w\nend repeat\n\
         repeat for each item w in \"itemDelimiter,rect,lockMessages\"\n\
         if w is not among the lines of the propertyNames then put w\nend repeat\n\
         repeat for each line w in the constantNames\nif value(w) is empty and w is not \"empty\" then put w\nend repeat\n\
         put \"ten\" is among the lines of constantNames()");
    assert_eq!(out, ["true"]);
}
