//! The revXML functions, as scripts call them (XML-1 to XML-7). What they
//! should give was seen in OXT-Beyond 9.7.1 on 2026-12-26, except where a
//! test says that libreXTalk differs.

use xt_core::{Host, Interpreter, Pending, XtError};

#[derive(Default)]
struct Out(Vec<String>);

impl Host for Out {
    fn message(&mut self, text: &str) {
        self.0.push(text.to_string());
    }
    fn read_url(&mut self, url: &str) -> Pending<Result<Vec<u8>, XtError>> {
        Pending::Ready(match url {
            "binfile:/books.xml" => Ok(b"<a xmlns:n='u'><n:b/></a>".to_vec()),
            _ => Err(XtError::new("no such file")),
        })
    }
}

fn run(script: &str) -> Result<Vec<String>, String> {
    let mut interp = Interpreter::new();
    xt_xml::register(&mut interp);
    let mut out = Out::default();

    interp.run_source(script, &mut out).map_err(|e| e.message)?;
    Ok(out.0)
}

/// `'` as a quote, but not in the text of an error.
fn quoted(text: &str) -> String {
    match text.starts_with("xmlerr") {
        true => text.to_string(),
        false => text.replace('\'', "\""),
    }
}

/// Each of `calls`, on a tree of `xml` in `t`, with what it gives.
fn check(xml: &str, calls: &[(&str, &str)]) {
    let mut script = format!(
        "put replaceText(\"{xml}\",\"'\",quote) into x\n\
         put revXMLCreateTree(x,true,true,false) into t\n"
    );
    for (call, _) in calls {
        // A command: what counts is the result.
        if call.starts_with("revXML") && !call.contains('(') {
            script.push_str(&format!("{call}\nput \"[\" & the result & \"]\"\n"));
        } else {
            script.push_str(&format!("put \"[\" & {call} & \"]\"\n"));
        }
    }
    let said = run(&script).unwrap_or_else(|e| panic!("{e}\n{script}"));
    assert_eq!(said.len(), calls.len(), "{said:?}");
    for ((call, want), got) in calls.iter().zip(said) {
        assert_eq!(got, format!("[{}]", quoted(want)), "{call}");
    }
}

const ROOT: &str = "<?xml version='1.0'?><root a='1' b='x &amp; y'><!-- c -->Text<kid>One</kid>\
    Tail<kid n='2'>Two<sub/></kid><other><![CDATA[<raw>]]></other><empty/></root>";

#[test]
fn xml_1_and_5_reading_a_tree() {
    let whole = "<?xml version='1.0'?>\n<root a='1' b='x &amp; y'><!-- c -->Text<kid>One</kid>\
        Tail<kid n='2'>Two<sub/></kid><other><![CDATA[<raw>]]></other><empty/></root>\n";
    check(
        ROOT,
        &[
            ("t", "1"),
            ("revXMLRootNode(t)", "root"),
            ("revXMLNodeContents(t,\"/root\")", "Text"),
            ("revXMLNodeContents(t,\"root/kid[2]\")", "Two"),
            ("revXMLNodeContents(t,\"/ROOT/other\")", "<raw>"),
            ("revXMLNodeContents(t,\"/root/empty\")", ""),
            ("revXMLNodeContents(t,\"/\")", "Text"),
            ("revXMLNodeContents(t,\"\")", "Text"),
            ("revXMLNodeContents(t,\"/root/[2]\")", "Tail"),
            (
                "revXMLNodeContents(t,\"/root/none\")",
                "xmlerr, can't find element",
            ),
            (
                "revXMLNodeContents(t,\"/root/kid[7]\")",
                "xmlerr, can't find element",
            ),
            (
                "revXMLNodeContents(t,\"/root/*\")",
                "xmlerr, can't find element",
            ),
            (
                "revXMLNodeContents(99,\"/root\")",
                "xmlerr, bad document id",
            ),
            (
                "revXMLChildNames(t,\"/root\",comma,,false)",
                "kid,kid,other,empty",
            ),
            (
                "revXMLChildNames(t,\"/\",comma,,true)",
                "kid[1],kid[2],other[1],empty[1]",
            ),
            (
                "revXMLChildNames(t,\"/root\",comma,\"KID\",true)",
                "kid[1],kid[2]",
            ),
            (
                "revXMLChildNames(t,\"/root\",comma,,false,true)",
                ",kid,,kid,other,empty",
            ),
            ("revXMLChildNames(t,\"/root/empty\",comma,,true)", ""),
            (
                "revXMLChildContents(t,\"/root\",\"=\",\";\",true,-1)",
                "kid[1]=One;kid[2]=Two;sub[1]=;other[1]=<raw>;empty[1]=",
            ),
            (
                "revXMLChildContents(t,\"/root\",\"=\",\";\",false,1)",
                "kid=One;kid=Two;sub=;other=<raw>;empty=",
            ),
            (
                "revXMLChildContents(t,\"/root\",\"=\",\";\",\"full\",0)",
                "/root/kid[1]=One;/root/kid[2]=Two;/root/other=<raw>;/root/empty=",
            ),
            (
                "revXMLChildContents(t,\"/root\",\"=\",\";\",\"relative\",0)",
                "kid[1]=One;kid[2]=Two;other=<raw>;empty=",
            ),
            ("revXMLAttribute(t,\"/root\",\"b\")", "x & y"),
            (
                "revXMLAttribute(t,\"/root\",\"B\")",
                "xmlerr, can't find attribute",
            ),
            ("revXMLAttributes(t,\"/root\",\"=\",\";\")", "a=1;b=x & y"),
            ("revXMLAttributes(t,\"/root/empty\",\"=\",\";\")", ""),
            (
                "revXMLAttributeValues(t,\"/root\",\"kid\",\"n\",\";\",-1)",
                ";2",
            ),
            ("revXMLFirstChild(t,\"/root\")", "/root/kid[1]"),
            ("revXMLFirstChild(t,\"/root\",true)", "/root/[1]"),
            ("revXMLFirstChild(t,\"/root/empty\")", ""),
            ("revXMLNextSibling(t,\"/root/kid[1]\")", "/root/kid[2]"),
            ("revXMLNextSibling(t,\"/root/kid[1]\",true)", "/root/[2]"),
            ("revXMLNextSibling(t,\"/root/empty\")", ""),
            ("revXMLPreviousSibling(t,\"/root/kid[2]\")", "/root/kid[1]"),
            ("revXMLParent(t,\"/root/kid[2]/sub\")", "/root/kid[2]"),
            ("revXMLParent(t,\"/root\")", "/"),
            ("revXMLNumberOfChildren(t,\"/root\",\"\",-1)", "5"),
            ("revXMLNumberOfChildren(t,\"/root\",\"\",0)", "4"),
            ("revXMLNumberOfChildren(t,\"/root\",\"kid\",1)", "2"),
            (
                "revXMLMatchingNode(t,\"/\",\"kid\",\"n\",\"2\",-1)",
                "/root/kid[2]",
            ),
            ("revXMLMatchingNode(t,\"/\",\"kid\",\"n\",\"9\",-1)", ""),
            (
                "revXMLTree(t,\"/root\",\";\",\">\",true,-1)",
                "root[1];>kid[1];>kid[2];>>sub[1];>other[1];>empty[1]",
            ),
            (
                "revXMLTree(t,\"/root\",\";\",\">\",false,0)",
                "root;>kid;>kid;>other;>empty",
            ),
            ("revXMLText(t)", whole),
            ("revXMLText(t,,true)", whole),
            (
                "revXMLText(t,\"/root/kid[2]\")",
                "<kid n='2'>Two<sub/></kid>",
            ),
            ("revXMLTrees()", "1"),
            ("revXMLDeleteTree t", ""),
            ("revXMLDeleteTree t", "xmlerr, bad document id"),
            ("revXMLTrees()", ""),
        ],
    );
}

#[test]
fn xml_2_spaces_that_only_lay_a_document_out_are_dropped() {
    let list = "<list>  <i k='A'>&#65;&lt;&quot;</i>  <i k='b'/>  <?pi x?>  </list>";
    check(
        list,
        &[
            ("revXMLNodeContents(t,\"/list\")", ""),
            ("revXMLNodeContents(t,\"/list/i\")", "A<'"),
            (
                "revXMLText(t)",
                "<?xml version='1.0'?>\n<list><i k='A'>A&lt;'</i><i k='b'/><?pi x?></list>\n",
            ),
            (
                "revXMLText(t,,true)",
                "<?xml version='1.0'?>\n<list>\n  <i k='A'>A&lt;'</i>\n  <i k='b'/>\n  <?pi x?>\n</list>\n",
            ),
            ("revXMLMatchingNode(t,\"/\",\"\",\"k\",\"a\",-1)", "/list/i[1]"),
            ("revXMLMatchingNode(t,\"/\",\"\",\"k\",\"a\",-1,true)", ""),
            ("revXMLAttributeValues(t,\"/list\",\"\",\"k\",\";\",0)", "A;b"),
        ],
    );
    // Beside text, and alone in an element, they stay.
    let end = "\n";
    for (from, to) in [
        ("<a><b/> <i/>Text <u/> </a>", "<a><b/><i/>Text <u/> </a>"),
        ("<a>T<b> </b> <i/></a>", "<a>T<b> </b> <i/></a>"),
        (
            "<a xml:space='preserve'> <b/> </a>",
            "<a xml:space='preserve'> <b/> </a>",
        ),
    ] {
        let want = format!("<?xml version='1.0'?>\n{to}{end}");
        check(from, &[("revXMLText(t)", &want)]);
    }
}

#[test]
fn xml_3_what_is_not_xml_is_an_error_or_passed_over() {
    let read = |xml: &str, strict: bool| {
        let script = format!(
            "put revXMLCreateTree(replaceText(\"{xml}\",\"'\",quote),{strict},true,false) into t\n\
             if t is an integer then put revXMLText(t,\"/a\") else put t"
        );
        run(&script).unwrap().join("|").replace('"', "'")
    };
    // OpenXTalk's own words where they were seen.
    for (xml, why) in [
        ("", "Document is empty"),
        ("hello", "Start tag expected, '<' not found"),
        (
            "<a><b></a>",
            "Opening and ending tag mismatch: b line 1 and a",
        ),
        ("<a><b></b>", "Premature end of data in tag a line 1"),
        ("<a>&nbsp;</a>", "Entity 'nbsp' not defined"),
        ("<a x=1/>", "Couldn't find end of Start Tag a line 1"),
        ("<a/><b/>", "Extra content at the end of the document"),
        ("<a b='1' b='2'/>", "Attribute b redefined"),
        ("<a>a & b</a>", "an & by itself, line 1: write &amp;"),
        ("<a><</a>", "a < that starts no tag, line 1: write &lt;"),
        ("</a>", "a < that starts no tag, line 1: write &lt;"),
    ] {
        assert_eq!(read(xml, true), format!("xmlerr, can't parse xml\n{why}\n"));
    }
    for (xml, want) in [
        ("<a><b></a>", "<a><b/></a>"),
        ("<a>&nbsp;x & y <b>z</a>", "<a>x  y <b>z</b></a>"),
        (
            "<a x=1 y b='1' b='2'>1 < 2</a>",
            "<a x='1' y='' b='1'>1 &lt; 2</a>",
        ),
        ("<a>x</c></a><z/>", "<a>x</a>"),
        ("<a><b", "<a><b/></a>"),
    ] {
        assert_eq!(read(xml, false), want, "{xml}");
    }
    // Only looked at, and the wrong number of arguments.
    let said = run("put revXMLCreateTree(\"<a/>\",true,false,false) && revXMLTrees()").unwrap();
    assert_eq!(said, ["0 "]);
    let e = run("get revXMLCreateTree(\"<a/>\")").unwrap_err();
    assert!(e.contains("xmlerr, invalid number of arguments"), "{e}");
}

#[test]
fn xml_4_a_documents_own_entities() {
    let doc = "<!-- top --><!DOCTYPE r [<!ENTITY co 'Acme &amp; &x;'><!ENTITY x 'Sons'><!ENTITY f SYSTEM 'file:/etc/passwd'>]>\
               <r k='&co;'>T &co;</r>";
    check(
        doc,
        &[
            ("revXMLAttribute(t,\"/r\",\"k\")", "Acme & Sons"),
            ("revXMLText(t,\"/r\")", "<r k='Acme &amp; Sons'>T &co;</r>"),
            (
                "(revXMLText(t) contains \"<!DOCTYPE r [<!ENTITY co\")",
                "true",
            ),
        ],
    );
    // One from a file is never read.
    let outside = doc.replace("T &co;", "&f;");
    check(
        &outside,
        &[("t", "xmlerr, can't parse xml\nEntity 'f' not defined\n")],
    );
    // A small document can't stand for gigabytes.
    let mut laughs = String::from("<!DOCTYPE r [<!ENTITY l0 'ha ha ha ha'>");
    for n in 1..12 {
        let used = format!("&l{};", n - 1).repeat(10);
        laughs.push_str(&format!("<!ENTITY l{n} '{used}'>"));
    }
    laughs.push_str("]><r>&l11;</r>");
    let why = "xmlerr, can't parse xml\nthe document's entities stand for too much text\n";
    check(&laughs, &[("t", why)]);
    // Nor can one nested without end stop the program.
    let deep = "<a>".repeat(5000);
    let why = "xmlerr, can't parse xml\nmore than 256 elements inside each other\n";
    check(&deep, &[("t", why)]);
}

#[test]
fn xml_5_names_with_prefixes() {
    let doc = "<r><n:e xmlns:n='u' n:y='9' z='8'/></r>";
    check(
        doc,
        &[
            ("revXMLChildNames(t,\"/r\",comma,,false)", "e"),
            (
                "revXMLAttributes(t,\"/r/e\",\"=\",\";\")",
                "y=9;z=8;xmlns=u",
            ),
            ("revXMLAttribute(t,\"/r/e\",\"y\")", "9"),
            (
                "revXMLAttribute(t,\"/r/n:e\",\"y\")",
                "xmlerr, can't find element",
            ),
            ("revXMLText(t,\"/r\")", doc),
            ("revXMLCreateTreeWithNamespaces(x,true,true,false)", "2"),
            ("revXMLChildNames(2,\"/r\",comma,,false)", "n:e"),
            (
                "revXMLAttributes(2,\"/r/n:e\",\"=\",\";\")",
                "xmlns:n=u;n:y=9;z=8",
            ),
            ("revXMLAttribute(2,\"/r/n:e\",\"n:y\")", "9"),
        ],
    );
}

#[test]
fn xml_7_changing_a_tree() {
    check(
        "<list><i k='A'>a</i><i k='b'/></list>",
        &[
            ("revXMLAddNode t,\"/list\",\"n\",\"x < y & z\"", "/list/n"),
            (
                "revXMLAddNode t,\"/list\",\"first\",\"\",\"before\"",
                "/list/first",
            ),
            (
                "revXMLAddNode t,\"/nope\",\"n\",\"\"",
                "xmlerr, can't find element",
            ),
            (
                "revXMLSetAttribute t,\"/list/n\",\"w\",\"1\" & quote & \"<\"",
                "",
            ),
            ("revXMLSetAttribute t,\"/list/i[2]\",\"k\",\"B\"", ""),
            ("revXMLPutIntoNode t,\"/list/i[2]\",\"new & text\"", ""),
            // libreXTalk adds both, as the Dictionary says; OXT the first.
            (
                "revXMLAppend t,\"/list\",\"<z>1</z><z>2</z>\"",
                "/list/z[1]",
            ),
            (
                "revXMLAppend t,\"/list\",\"plain\"",
                "xmlerr, can't parse xml\nStart tag expected, '<' not found\n",
            ),
            ("revXMLDeleteNode t,\"/list/i[1]\"", ""),
            (
                "revXMLInsertNode t,\"/list/n\",\"s\",\"in\",\"before\"",
                "/list/s",
            ),
            (
                "revXMLMoveNode t,\"/list/z[2]\",\"/list/n\",\"before\",\"sibling\"",
                "/list/z[1]",
            ),
            (
                "revXMLCopyNode t,\"/list/s\",\"/list/first\"",
                "/list/first/s",
            ),
            (
                "revXMLMoveNode t,\"/list\",\"/list/n\"",
                "xmlerr, a node can't be moved into itself",
            ),
            (
                "revXMLInsertNode t,\"/list\",\"two\",\"\"",
                "xmlerr, a document has only one root",
            ),
            // OXT writes a document nothing can read.
            (
                "revXMLSetAttribute t,\"/list\",\"bad name\",1",
                "xmlerr, \"bad name\" can't be a name in XML",
            ),
            (
                "revXMLText(t)",
                "<?xml version='1.0'?>\n<list><first><s>in</s></first><i k='B'>new &amp; text</i>\
                 <s>in</s><z>2</z><n w='1&quot;&lt;'>x &lt; y &amp; z</n><z>1</z></list>\n",
            ),
            ("revXMLDeleteNode t,\"/list\"", ""),
            ("revXMLText(t)", "<?xml version='1.0'?>\n"),
        ],
    );
    check(
        "<r>T1<b/>T2<c/></r>",
        &[
            ("revXMLPutIntoNode t,\"/r\",\"NEW\",true", ""),
            ("revXMLText(t,\"/r\")", "<r>NEW<b/><c/></r>"),
            ("revXMLPutIntoNode t,\"/r\",\"\"", ""),
            ("revXMLText(t,\"/r\")", "<r></r>"),
        ],
    );
}

#[test]
fn xml_6_letters_outside_ascii() {
    let said = run(
        "put revXMLCreateTree(\"<a>&#233;</a>\",true,true,false) into t\n\
         put revXMLNodeContents(t,\"/a\") is textEncode(\"é\",\"UTF-8\")\n\
         put textDecode(revXMLNodeContents(t,\"/a\"),\"UTF-8\")\n\
         put revXMLText(t,\"/a\")\n\
         put \"<?xml version='1.0' encoding='UTF-8'?><a>é→</a>\" into x\n\
         put revXMLCreateTree(textEncode(x,\"UTF-8\"),true,true,false) into t\n\
         put textDecode(revXMLNodeContents(t,\"/a\"),\"UTF-8\")\n\
         put textDecode(revXMLText(t),\"UTF-8\")\n\
         put \"<?xml version='1.0' encoding='ISO-8859-1'?><a>\" & numToChar(233) & \"</a>\" into x\n\
         put revXMLCreateTree(x,true,true,false) into t\n\
         put textDecode(revXMLNodeContents(t,\"/a\"),\"UTF-8\")\n\
         revXMLPutIntoNode t,\"/a\",textEncode(\"ü\",\"UTF-8\")\n\
         put textDecode(revXMLNodeContents(t,\"/a\"),\"UTF-8\")",
    )
    .unwrap();
    assert_eq!(
        said,
        [
            "true",
            "é",
            "<a>&#xE9;</a>",
            "é→",
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<a>é→</a>\n",
            "é",
            "ü"
        ]
    );
}

#[test]
fn xml_1_reading_a_file() {
    let said = run(
        "put revXMLCreateTreeFromFile(\"/books.xml\",true,true,false) into t\n\
         put revXMLChildNames(t,\"/a\",comma,,false)\n\
         put revXMLCreateTreeFromFileWithNamespaces(\"/books.xml\",true,true,false) into t\n\
         put revXMLChildNames(t,\"/a\",comma,,false)\n\
         put revXMLCreateTreeFromFile(\"/none.xml\",true,true,false)",
    )
    .unwrap();
    assert_eq!(said[..2], ["b", "n:b"]);
    let why = "xmlerr, can't parse xml\nfailed to load \"/none.xml\":";
    assert!(said[2].starts_with(why), "{}", said[2]);
}

/// Our own names (maintainer, 2026-12-26); the rest of these tests use
/// OpenXTalk's, which are synonyms.
#[test]
fn xml_1_our_names() {
    let said = run(
        "put XMLCreateTreeFromFile(\"/books.xml\",true,true,false) into t\n\
         XMLAddNode t, \"/a\", \"c\", \"1\"\n\
         put the result && revXMLNodeContents(t, \"/a/c\")\n\
         XMLDeleteTree t\n\
         put XMLTrees() is empty",
    );
    assert_eq!(said.unwrap(), ["/a/c 1", "true"]);
}

const SHOP: &str = "<shop><book lang='en' id='a'><title>Low <b>Tide</b></title><price>12.50</price></book><book lang='fr' id='b'><title>Marée</title><price>40</price></book><cd/>end</shop>";

/// What each XPath gives on SHOP: where, and the text there.
#[test]
fn xpath_finds_nodes_and_works_out_values() {
    // XML-8, from the W3C's XPath 1.0; not compared with OpenXTalk yet.
    let cases = [
        (
            "/shop/book/title",
            "/shop/book[1]/title\n/shop/book[2]/title",
        ),
        ("//book[price<20]", "/shop/book[1]"),
        ("//book[2]/@id", "/shop/book[2]/@id"),
        ("//book[last()]/title", "/shop/book[2]/title"),
        (
            "//title | //cd",
            "/shop/book[1]/title\n/shop/book[2]/title\n/shop/cd",
        ),
        ("//price/ancestor::*[1]", "/shop/book[1]\n/shop/book[2]"),
        ("//cd/preceding-sibling::*[1]", "/shop/book[2]"),
        (
            "//b/following::price",
            "/shop/book[1]/price\n/shop/book[2]/price",
        ),
        ("//cd/preceding::b", "/shop/book[1]/title/b"),
        ("//b/..", "/shop/book[1]/title"),
        ("(//price)[2]", "/shop/book[2]/price"),
        ("/shop/text()", "/shop/[1]"),
        ("//book[@lang='fr' and not(@x)]", "/shop/book[2]"),
        ("//book[starts-with(title, 'Low')]", "/shop/book[1]"),
        ("//Book", ""),
        ("/", "/"),
        // As LiveCode's Dictionary writes them.
        ("/shop/book[price<20]/", "/shop/book[1]"),
        ("/shop/book/[price<20]/title", "/shop/book[1]/title"),
        // Values.
        ("count(//book)", "2"),
        ("sum(//price)", "52.5"),
        ("sum(//price) div 2 - -1", "27.25"),
        ("7 mod 3 * 2", "2"),
        ("string(//title)", "Low Tide"),
        ("concat(name(//@id), '-', local-name(/*))", "id-shop"),
        ("substring('12345', 1.5, 2.6)", "234"),
        ("substring-before('1999/04', '/')", "1999"),
        ("translate('bar', 'abr', 'AB')", "BA"),
        ("normalize-space('  a  b ')", "a b"),
        ("//price > 30", "true"),
        ("//price = 'x'", "false"),
        ("number('1e5')", "NaN"),
        ("round(-2.5)", "-2"),
        ("1 div 0", "Infinity"),
    ];
    for (path, wanted) in cases {
        let script = format!(
            "put XMLCreateTree(replaceText(\"{SHOP}\", \"'\", quote), true, true, false) into t\nput XMLEvaluateXPath(t, \"{path}\")"
        );
        assert_eq!(run(&script).unwrap(), vec![wanted], "{path}");
    }
}

#[test]
fn xpath_gives_the_text_and_says_what_is_wrong() {
    let ask = |call: &str| {
        let script =
            format!("put revXMLCreateTree(\"{SHOP}\", true, true, false) into t\nput {call}");
        run(&script).unwrap().join("|")
    };
    assert_eq!(ask("XMLDataFromXPathQuery(t, \"//price\")"), "12.50\n40");
    assert_eq!(ask("revXMLDataFromXPathQuery(t, \"//@id\", comma)"), "a,b");
    let both = "XMLDataFromXPathQuery(t, \"//book\", comma, \";\")";
    assert_eq!(
        ask(&format!("textDecode({both}, \"UTF-8\")")),
        "Low ,Tide,12.50;Marée,40"
    );
    for (bad, why) in [
        ("//book[", "a name is missing"),
        ("//book[1", "\"]\" is missing"),
        ("bogus(1)", "no function bogus()"),
        ("side::a", "no axis \"side\""),
        ("a b", "after its end"),
        ("1 | 2", "only nodes"),
    ] {
        let said = ask(&format!("revXMLEvaluateXPath(t, \"{bad}\")"));
        assert!(said.starts_with("xmlerr") && said.contains(why), "{said}");
    }
    let deep = format!("{}1{}", "(".repeat(5000), ")".repeat(5000));
    let said = ask(&format!("XMLEvaluateXPath(t, \"{deep}\")"));
    assert!(said.contains("nested too deeply"), "{said}");
}

#[test]
fn xpath_names_have_prefixes_only_with_namespaces() {
    for (how, path, wanted) in [
        ("XMLCreateTree", "//b", "/a/b"),
        ("XMLCreateTreeWithNamespaces", "//b", ""),
        ("XMLCreateTreeWithNamespaces", "//n:b", "/a/n:b"),
        ("XMLCreateTreeWithNamespaces", "//n:*", "/a/n:b"),
        ("XMLCreateTreeWithNamespaces", "namespace-uri(//n:b)", "u"),
    ] {
        let script = format!("put {how}(\"<a xmlns:n='u'><n:b/></a>\", true, true, false) into t\nput XMLEvaluateXPath(t, \"{path}\")");
        assert_eq!(run(&script).unwrap(), vec![wanted], "{how} {path}");
    }
}

/// What checking `xml` against `dtd` gives, after its first line.
fn validate(xml: &str, dtd: &str) -> String {
    let dtd = dtd.replace('\n', " ");
    let script = format!("put XMLCreateTree(\"{xml}\", true, true, false) into t\nput revXMLValidateDTD(t, \"{dtd}\")");
    let said = run(&script).unwrap().join("|");
    match said.strip_prefix("xmlerr, the document doesn't fit its DTD\n") {
        Some(problems) => problems.to_string(),
        None => said,
    }
}

#[test]
fn a_document_is_checked_against_a_dtd() {
    // XML-9, from the XML specification's rules.
    let dtd = "<!-- a list --><!ENTITY % text '(#PCDATA|b)*'>
<!ELEMENT list (head?, (item | note)+)><!ELEMENT head EMPTY>
<!ELEMENT item %text;><!ELEMENT note ANY><!ELEMENT b (#PCDATA)>
<!ATTLIST item id ID #REQUIRED kind (big|small) 'big' see IDREF #IMPLIED v CDATA #FIXED '1'>";
    let ok = "<list><head/><item id='a'>x<b>y</b></item><note><b/></note><item id='c' kind='small' see='a' v='1'/></list>";
    assert_eq!(validate(ok, dtd), "");
    for (bad, why) in [
        (
            "<list><head/></list>",
            "list: it has head, but must have (head?, (item | note)+)",
        ),
        ("<list>x<note/></list>", "list: text can't be in it"),
        (
            "<list><note/><head/></list>",
            "list: it has note, head, but must have (head?, (item | note)+)",
        ),
        (
            "<list><head>x</head><note/></list>",
            "head: it must be empty",
        ),
        ("<list><item/></list>", "item: the attribute id is missing"),
        (
            "<list><item id='a' z='1'/></list>",
            "item: the attribute z isn't declared",
        ),
        (
            "<list><item id='a'/><item id='a'/></list>",
            "item: the ID \"a\" is used twice",
        ),
        (
            "<list><item id='a' see='q'/></list>",
            "item: nothing has the ID \"q\"",
        ),
        (
            "<list><item id='a' kind='huge'/></list>",
            "item: kind is \"huge\", not one of big, small",
        ),
        ("<list><item id='a' v='2'/></list>", "item: v must be \"1\""),
        (
            "<list><item id='a'><note/></item></list>",
            "item: note can't be in it",
        ),
        (
            "<list><note><q/></note></list>",
            "q: the element isn't declared",
        ),
    ] {
        assert_eq!(validate(bad, dtd), why, "{bad}");
    }
    for (dtd, why) in [
        ("<!ELEMENT a (b", "isn't closed"),
        ("<!ELEMENT a (b,c|d)>", "\"|\" isn't expected"),
        ("nonsense", "isn't a declaration"),
        ("%x;", "has no text here"),
        ("<!ENTITY % x '%x;'>%x;", "use each other"),
    ] {
        let said = validate("<a/>", dtd);
        assert!(
            said.starts_with("xmlerr, can't read the DTD") && said.contains(why),
            "{said}"
        );
    }
}

#[test]
fn a_long_list_is_checked_quickly() {
    // Following every way at once keeps `(a*)*` from taking forever.
    let xml = format!("<l>{}</l>", "<a/>".repeat(5000));
    let start = std::time::Instant::now();
    assert_eq!(
        validate(&xml, "<!ELEMENT l ((a*)*, a?)><!ELEMENT a EMPTY>"),
        ""
    );
    assert!(start.elapsed().as_secs() < 20);
}

#[test]
fn a_dtd_is_added_to_a_tree() {
    let said = run(
        "put XMLCreateTree(\"<a><b/></a>\", true, true, false) into t
put revXMLValidateDTD(t, empty)
revXMLAddDTD t, \"<!ELEMENT a (b)> <!ELEMENT b EMPTY>\"
put the result is empty
put XMLText(t) contains \"<!DOCTYPE a [\"
put XMLValidateDTD(t, empty) is empty
XMLAddDTD t, \"<!ELEMENT a EMPTY>\"
put XMLValidateDTD(t, empty)
XMLAddDTD t, \"bad\"
put the result",
    )
    .unwrap();
    assert_eq!(said[0], "xmlerr, the document has no DTD");
    assert_eq!(said[1..4], ["true", "true", "true"]);
    assert!(said[4].contains("a: it must be empty") && said[4].contains("b: the element"));
    assert!(said[5].starts_with("xmlerr, can't read the DTD"));
}

#[test]
fn messages_are_sent_as_a_document_is_read() {
    // XML-10, the messages' names from LiveCode's Dictionary.
    let rev = "set the script of this card to \"on revXMLStartTree; put begin; end revXMLStartTree\" & return & \"on revStartXMLNode n, a; put n && a; end revStartXMLNode\" & return & \"on revStartXMLData d; put d; end revStartXMLData\" & return & \"on revEndXMLNode n; put slash & n; end revEndXMLNode\" & return & \"on revXMLEndTree; put done; end revXMLEndTree\"
put revXMLCreateTree(\"<a k='1'>x<b/></a>\", true, false, true)
put XMLTrees() is empty
put revXMLCreateTree(\"<a><b></a>\", true, true, true) begins with \"xmlerr\"";
    let wanted = [
        "begin", "a k,1", "x", "b ", "/b", "/a", "done", "0", "true", "true",
    ];
    assert_eq!(run(rev).unwrap(), wanted);
    // Our own names come first, and then OpenXTalk's aren't sent.
    let ours = "set the script of this card to \"on XMLStartNode n; put n; end XMLStartNode\" & return & \"on revStartXMLNode n; put no; end revStartXMLNode\"
get XMLCreateTree(\"<a/>\", true, false, true)";
    assert_eq!(run(ours).unwrap(), ["a"]);
}
