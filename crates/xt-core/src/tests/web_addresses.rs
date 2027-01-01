//! Web addresses (URL-12 to URL-16), with a host that plays the web.

use super::*;
use crate::foreign::ForeignCall;
use crate::web::{WebReply, WebRequest};
use crate::HostReply;

/// A host whose web has one page, "https://a.org/page".
#[derive(Default)]
struct Web {
    out: Vec<String>,
    asked: Vec<WebRequest>,
    /// Answer later, as a page does.
    later: bool,
}

fn answer(request: &WebRequest) -> Value {
    let found = request.url == "https://a.org/page" || request.method != "GET";
    let reply = WebReply {
        problem: if found { "" } else { "404 Not Found" }.into(),
        headers: "HTTP/1.1 200 OK".into(),
        body: format!(
            "{} {}",
            request.method,
            String::from_utf8_lossy(&request.data)
        )
        .into(),
    };
    reply.to_value()
}

impl Host for Web {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn call_foreign(&mut self, call: &ForeignCall) -> Pending<Result<Value, XtError>> {
        assert_eq!((call.library, call.name), ("web", "webRequest"));
        let request = WebRequest::from_args(&call.args).unwrap();
        let answer = answer(&request);
        self.asked.push(request);
        if self.later {
            return Pending::Later;
        }
        Pending::Ready(Ok(answer))
    }
}

fn on_the_web(script: &str) -> Web {
    let mut host = Web::default();
    Interpreter::new().run_source(script, &mut host).unwrap();
    host
}

#[test]
fn url_12_reading_a_web_address() {
    let host = on_the_web(
        "get url \"https://a.org/page\"
put it & \"/\" & the result
put url \"https://a.org/none\" into x
put x & \"/\" & the result
get url \"https://a.org/page\"
put the result is empty",
    );
    assert_eq!(host.out, ["GET /", "/error 404 Not Found", "true"]);
}

#[test]
fn url_13_sending_to_a_web_address() {
    let host = on_the_web(
        "post \"a=\" & 1 to url \"https://a.org/form\"
put it
put \"new\" into url \"https://a.org/file\"
delete url (\"https://a.org/\" & \"file\")
put the result is empty",
    );
    assert_eq!(host.out, ["POST a=1", "true"]);
    let asked: Vec<String> = host
        .asked
        .iter()
        .map(|r| {
            format!(
                "{} {} {}",
                r.method,
                r.url,
                String::from_utf8_lossy(&r.data)
            )
        })
        .collect();
    assert_eq!(
        asked,
        [
            "POST https://a.org/form a=1",
            "PUT https://a.org/file new",
            "DELETE https://a.org/file "
        ]
    );
    assert!(run_err("put 1 after url \"http://a.org\"")
        .message
        .contains("not after"));
    assert!(run_err("post 1 to url \"file:x\"")
        .message
        .contains("isn't one"));
    // `post` is still a name a script can give a handler.
    assert_eq!(run("post 3\non post n\nput n\nend post"), ["3"]);
}

#[test]
fn url_14_the_http_headers_go_with_each_request() {
    let host = on_the_web(
        "set the httpHeaders to \"X-A: 1\" & return & \"X-B: 2\"
set the socketTimeoutInterval to 2500
get url \"https://a.org/page\"
put line 2 of the httpHeaders
set the httpHeaders to empty
get url \"ftp://a.org/page\"",
    );
    assert_eq!(host.out, ["X-B: 2"]);
    assert_eq!(host.asked[0].headers, "X-A: 1\nX-B: 2");
    assert_eq!(
        (host.asked[0].timeout, host.asked[1].headers.as_str()),
        (2500, "")
    );
}

#[test]
fn url_12_an_answer_that_comes_later() {
    let mut host = Web {
        later: true,
        ..Web::default()
    };
    let mut interp = Interpreter::new();
    interp
        .load("put url \"https://a.org/page\" && \"read\"")
        .unwrap();
    assert_eq!(interp.run(&mut host).unwrap(), Status::Waiting);
    let given = answer(&host.asked[0]);
    interp.reply(HostReply::Foreign(Ok(given))).unwrap();
    interp.run(&mut host).unwrap();
    assert_eq!(host.out, ["GET  read"]);
}

#[test]
fn url_16_without_the_web_the_result_says_why() {
    let out = run("get url \"https://a.org/page\"\nput \"[\" & it & \"]\" && the result");
    assert_eq!(
        out,
        ["[] error webRequest: this program has no web library"]
    );
    // URL-3: the permission is the one for web addresses.
    let mut host = Web::default();
    for script in [
        "get url \"ftp://a.org\"",
        "post 1 to url \"http://a.org\"",
        "delete url \"http://a.org\"",
    ] {
        let script = format!("set the userLevel to 5\n{script}");
        assert!(Interpreter::new().run_source(&script, &mut host).is_err());
    }
    assert!(host.asked.is_empty());
}

// ----- in the background (URL-17 to URL-20) -----------------------------------

use crate::web::WebNews;

/// A host that loads in the background: the test says what comes, and when.
#[derive(Default)]
struct Loader {
    out: Vec<String>,
    started: Vec<(u64, WebRequest)>,
    stopped: Vec<u64>,
    news: Vec<(u64, WebNews)>,
}

impl Host for Loader {
    fn message(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn web_start(&mut self, id: u64, request: &WebRequest) -> Result<(), XtError> {
        self.started.push((id, request.clone()));
        Ok(())
    }
    fn web_stop(&mut self, id: u64) {
        self.stopped.push(id);
    }
    fn poll_web(&mut self) -> Vec<(u64, WebNews)> {
        std::mem::take(&mut self.news)
    }
}

impl Loader {
    fn run(&mut self, interp: &mut Interpreter, script: &str) -> Vec<String> {
        self.out.clear();
        interp.run_source(script, self).unwrap();
        std::mem::take(&mut self.out)
    }
}

fn done(problem: &str, body: &str) -> WebNews {
    WebNews::Done(WebReply {
        problem: problem.into(),
        headers: "HTTP/1.1 200 OK\nX-A: 1".into(),
        body: body.into(),
    })
}

const LISTENER: &str = "create button \"L\"
set the script of button \"L\" to \"on came pUrl, pStatus\" & return & \"put pUrl && pStatus\" & return & \"end came\" & return & \"on start pUrl\" & return & \"load url pUrl with message came\" & return & \"end start\" & return & \"on progress pUrl, pStatus\" & return & \"put pStatus\" & return & \"end progress\"
";

#[test]
fn url_17_load_keeps_what_comes_and_tells_the_object() {
    let (mut host, mut interp) = (Loader::default(), Interpreter::new());
    let out = host.run(
        &mut interp,
        &format!(
            "{LISTENER}send \"start \" & quote & \"http://a.org/x\" & quote to button \"L\"
put the URLStatus of \"http://a.org/x\" & \"/\" & URLStatus(\"http://a.org/y\") & \"/\" & the cachedURLs
load url \"http://a.org/x\"
put the result"
        ),
    );
    assert_eq!(out, ["requested//", "error Previous request not completed"]);
    let (id, request) = host.started[0].clone();
    assert_eq!((host.started.len(), request.method.as_str()), (1, "GET"));
    host.news = vec![(
        id,
        WebNews::Loading {
            got: 3,
            total: Some(9),
        },
    )];
    assert_eq!(
        host.run(&mut interp, "wait 0 ticks\nput 1"),
        ["1"],
        "no message before it is done"
    );
    let status = "put URLStatus(\"http://a.org/x\")";
    assert_eq!(host.run(&mut interp, status), ["loading,3,9"]);
    host.news = vec![(id, done("", "page"))];
    assert_eq!(
        host.run(&mut interp, "put 2"),
        ["2", "http://a.org/x cached"]
    );
    // Now `url` has it without asking the web, which this host can't.
    assert_eq!(
        host.run(
            &mut interp,
            "put url \"http://a.org/x\" && the result & the cachedURLs\nput line 2 of libURLLastRHHeaders()"
        ),
        ["page http://a.org/x", "X-A: 1"]
    );
    // Loaded again, the message comes at once.
    assert_eq!(
        host.run(
            &mut interp,
            "send \"start \" & quote & \"http://a.org/x\" & quote to button \"L\""
        ),
        ["http://a.org/x cached"]
    );
    assert_eq!(host.started.len(), 1);
}

#[test]
fn url_17_news_comes_while_a_script_waits() {
    let (mut host, mut interp) = (Loader::default(), Interpreter::new());
    host.run(
        &mut interp,
        &format!("{LISTENER}send \"start \" & quote & \"http://a.org/x\" & quote to button \"L\""),
    );
    host.news = vec![(1, done("", "page"))];
    assert_eq!(
        host.run(
            &mut interp,
            "repeat until the URLStatus of \"http://a.org/x\" is \"cached\"\nend repeat\nput 1\nwait 50 milliseconds with messages\nput 2"
        ),
        ["1", "http://a.org/x cached", "2"]
    );
}

#[test]
fn url_18_unload_forgets_or_stops() {
    let (mut host, mut interp) = (Loader::default(), Interpreter::new());
    host.run(&mut interp, "load url \"http://a.org/x\"");
    let out = host.run(
        &mut interp,
        "unload url \"http://a.org/x\"
put \"[\" & the result & URLStatus(\"http://a.org/x\") & \"]\"
unload url \"http://a.org/x\"
put the result",
    );
    assert_eq!(out, ["[]", "can't find url"]);
    assert_eq!(host.stopped, [1]);
    // What still comes of it is dropped.
    host.news = vec![(1, done("", "late"))];
    assert_eq!(
        host.run(&mut interp, "put the cachedURLs is empty"),
        ["true"]
    );
}

#[test]
fn url_18_a_load_that_fails() {
    let (mut host, mut interp) = (Loader::default(), Interpreter::new());
    let start =
        format!("{LISTENER}send \"start \" & quote & \"http://a.org/x\" & quote to button \"L\"");
    host.run(&mut interp, &start);
    host.news = vec![(1, done("404 Not Found", "no such page"))];
    assert_eq!(
        host.run(&mut interp, "put 1"),
        ["1", "http://a.org/x error"]
    );
    assert_eq!(
        host.run(
            &mut interp,
            "put libURLErrorData(\"http://a.org/x\") & \"/\" & the cachedURLs"
        ),
        ["error 404 Not Found\nno such page/"]
    );
    // It can be tried again.
    host.run(&mut interp, "load url \"http://a.org/x\"");
    host.news = vec![(2, done("Connection timed out after 10 ms", ""))];
    host.run(&mut interp, "put 1");
    assert_eq!(
        host.run(&mut interp, "put URLStatus(\"http://a.org/x\")"),
        ["timeout"]
    );
    // A host that can't load at all: the same.
    assert_eq!(
        run("load url \"http://a.org\"\nput URLStatus(\"http://a.org\") && libURLErrorData(\"http://a.org\")"),
        ["error error this program can't load web addresses in the background"]
    );
}

#[test]
fn url_19_files_and_url_20_the_status_callback() {
    let (mut host, mut interp) = (Loader::default(), Interpreter::new());
    host.run(
        &mut interp,
        &format!(
            "{LISTENER}libURLSetStatusCallback \"progress\", the long id of button \"L\"
libURLDownloadToFile \"http://a.org/big\", \"/tmp/big\"
libURLftpUpload \"some text\", \"ftp://a.org/up\"
libURLftpUploadFile \"/tmp/it\", \"ftp://a.org/file\""
        ),
    );
    let asked: Vec<_> = host
        .started
        .iter()
        .map(|(_, r)| (r.method.as_str(), r.file.as_str(), r.data.len()))
        .collect();
    assert_eq!(
        asked,
        [
            ("GET", "/tmp/big", 0),
            ("PUT", "", 9),
            ("PUT", "/tmp/it", 0)
        ]
    );
    host.news = vec![
        (
            1,
            WebNews::Loading {
                got: 5,
                total: None,
            },
        ),
        (1, done("", "")),
        (2, done("", "")),
    ];
    assert_eq!(
        host.run(&mut interp, "put the cachedURLs is empty"),
        ["true", "loading,5,", "downloaded", "uploaded"]
    );
    host.run(&mut interp, "libURLSetStatusCallback");
    host.news = vec![(3, done("", ""))];
    assert!(host.run(&mut interp, "get 1").is_empty());
}

#[test]
fn url_17_a_stack_may_have_its_own_load() {
    assert_eq!(
        run("load url \"x\" with message \"m\"\nload 5\non load a, b\nput a && b\nend load"),
        ["x m", "5 "]
    );
    assert!(run_err("load url \"file:x\"").message.contains("isn't one"));
}
