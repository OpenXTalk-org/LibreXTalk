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
