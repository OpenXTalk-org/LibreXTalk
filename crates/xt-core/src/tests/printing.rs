//! Printing cards (PRN-1 to PRN-4).

use super::*;

/// A host that "prints" by noting, for each page, where each card went and
/// which part of it, as `card region @ rect`.
#[derive(Default)]
struct Printer {
    out: Capture,
    jobs: Vec<String>,
}

impl Host for Printer {
    fn message(&mut self, text: &str) {
        self.out.message(text);
    }
    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> {
        self.out.answer(prompt, buttons)
    }
    fn print(&mut self, job: &Value) -> Pending<Result<Vec<u8>, XtError>> {
        let get = |v: &Value, key: &str| {
            let a = v.as_array().expect("an array");
            a.get(key).cloned().unwrap_or_default()
        };
        let list = |v: &Value| -> Vec<Value> {
            let a = v.as_array().expect("a list");
            (1..)
                .map_while(|n: usize| a.get(&n.to_string()).cloned())
                .collect()
        };
        let pages = list(&get(job, "pages")).into_iter().map(|page| {
            let cards = list(&get(&page, "cards")).into_iter().map(|card| {
                let name = get(&get(&get(&card, "card"), "props"), "name");
                let (region, rect) = (get(&card, "region"), get(&card, "rect"));
                format!("{} {} @ {}", name.text(), region.text(), rect.text())
            });
            cards.collect::<Vec<_>>().join("; ")
        });
        let pages = pages.collect::<Vec<_>>().join(" | ");
        self.jobs
            .push(format!("{}: {pages}", get(job, "paper").text()));
        Pending::Ready(Ok(Vec::new()))
    }
}

fn print(script: &str) -> (Vec<String>, Vec<String>) {
    let setup = "set the rect of this stack to 0,0,200,100\nset the name of this card to \"a\"\n\
                 create card \"b\"\ncreate card \"c\"\ngo card \"a\"\n";
    let mut host = Printer::default();
    Interpreter::new()
        .run_source(&format!("{setup}{script}"), &mut host)
        .unwrap_or_else(|e| panic!("{script}: {e:?}"));
    (host.jobs, host.out.out)
}

#[test]
fn prn_1_print_prints_cards() {
    let one = "612,792: a 0,0,200,100 @ 72,72,272,172";
    let all = "612,792: a 0,0,200,100 @ 72,72,272,172; b 0,0,200,100 @ 308,72,508,172; \
               c 0,0,200,100 @ 72,208,272,308";
    for (script, job) in [
        ("print this card", one),
        ("print card", one),
        ("print card \"a\"", one),
        ("print card 1 of this stack", one),
        ("print all cards", all),
        ("print cards", all),
        ("print this stack", all),
        ("print 3 cards", all),
        ("print (1 + 1 + 1) cards", all),
        (
            "set the marked of card \"b\" to true\nprint marked cards",
            "612,792: b 0,0,200,100 @ 72,72,272,172",
        ),
        // From the current card, and no further than the last.
        (
            "go card \"c\"\nprint 5 cards",
            "612,792: c 0,0,200,100 @ 72,72,272,172",
        ),
        (
            "print this card from 10,20 to 60,50",
            "612,792: a 10,20,60,50 @ 72,72,122,102",
        ),
        (
            "print this card from 10,20 to 60,50 into 0,0,612,300",
            "612,792: a 10,20,60,50 @ 0,0,612,300",
        ),
    ] {
        assert_eq!(print(script).0, [job], "{script}");
    }
    // None marked: nothing to print.
    assert!(print("print marked cards").0.is_empty());
    // A script's own handler still has the name.
    let (jobs, out) = print("on print x\nput \"mine\" && x\nend print\nprint \"hi\"");
    assert!(jobs.is_empty());
    assert_eq!(out, ["mine hi"]);
}

#[test]
fn prn_2_open_and_close_printing_make_one_job() {
    let (jobs, _) = print(
        "open printing\nrepeat with x = 1 to 2\nprint card x\nend repeat\n\
         print break\nprint card 3\nclose printing",
    );
    assert_eq!(
        jobs,
        [
            "612,792: a 0,0,200,100 @ 72,72,272,172; b 0,0,200,100 @ 308,72,508,172 | \
          c 0,0,200,100 @ 72,72,272,172"
        ]
    );
    // Without it, each `print` is a job of its own.
    assert_eq!(print("print card 1\nprint card 2").0.len(), 2);
    // An empty job is one blank page, as OpenXTalk's Dictionary says.
    assert_eq!(print("open printing\nclose printing").0, ["612,792: "]);
    // Canceled: nothing prints until the job is closed.
    let (jobs, out) = print(
        "open printing with dialog as sheet\nprint card 1\ncancel printing\nprint card 2\n\
         close printing\nput the result\nprint card 3",
    );
    assert_eq!(jobs, ["612,792: c 0,0,200,100 @ 72,72,272,172"]);
    assert_eq!(out, ["Cancel"]);
    // A card is printed as it was at its `print`.
    let (jobs, _) =
        print("open printing\nprint this card\nset the name of this card to \"z\"\nclose printing");
    assert!(jobs[0].contains(": a "), "{jobs:?}");
}

#[test]
fn prn_3_the_settings_say_where_cards_go() {
    let (jobs, _) = print(
        "set the printMargins to 10,20,10,20\nset the printGutters to 5,7\nset the printScale to 0.5\n\
         set the printPaperOrientation to \"landscape\"\nset the printRowsFirst to false\nprint all cards",
    );
    assert_eq!(
        jobs,
        [
            "792,612: a 0,0,200,100 @ 10,20,110,70; b 0,0,200,100 @ 10,77,110,127; \
          c 0,0,200,100 @ 10,134,110,184"
        ]
    );
    // No room for the next: a new page.
    let (jobs, _) = print("set the printPaperSize to 344,300\nprint all cards");
    assert_eq!(
        jobs,
        [
            "344,300: a 0,0,200,100 @ 72,72,272,172 | b 0,0,200,100 @ 72,72,272,172 | \
          c 0,0,200,100 @ 72,72,272,172"
        ]
    );
    let (_, out) = print(
        "set the printScale to 2\nreset printing\nput the printScale && the printMargins && the printGutters\n\
         try\nset the printMargins to 1,2\ncatch e\nput e\nend try\n\
         try\nset the printScale to 0\ncatch e\nput e\nend try",
    );
    assert_eq!(
        out,
        [
            "1 72,72,72,72 36,36",
            "The printMargins is 4 numbers with commas between, 0 or above, not \"1,2\"",
            "The printScale is a number above 0, not \"0\"",
        ]
    );
}

#[test]
fn prn_1_what_cannot_be_printed_yet_says_so() {
    let say = |line: &str| {
        let script = format!("create button \"B\"\ntry\n{line}\ncatch e\nput e\nend try");
        print(&script).1.join("/")
    };
    assert!(say("print button \"B\"").contains("not a control by itself yet"));
    assert!(say("answer printer").contains("can't ask about the printer yet"));
    assert!(say("answer page setup").contains("can't ask about the printer yet"));
    assert!(say("open printing to pdf \"a.pdf\"").contains("choose PDF"));
    assert!(say("print this card into 5,5,1,1").contains("is not left,top,right,bottom"));
}
