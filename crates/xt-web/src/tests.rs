//! These use no network: what curl is told is checked as text, and a small
//! script stands in for it. The one with the real curl and a site is in
//! `crates/xt-cli`, and only runs when asked for.

use super::*;

fn request(method: &str, url: &str) -> WebRequest {
    WebRequest {
        method: method.into(),
        url: url.into(),
        headers: String::new(),
        data: Vec::new(),
        timeout: 2500,
    }
}

fn told(request: &WebRequest) -> String {
    settings(request, Path::new("/t/headers"), Path::new("/t/body"))
}

#[test]
fn url_12_what_curl_is_told() {
    let get = told(&request("GET", " https://a.org/a b[1].txt "));
    assert!(
        get.contains("url = \"https://a.org/a%20b[1].txt\"\n"),
        "{get}"
    );
    assert!(get.contains("connect-timeout = \"2.500\"\n"));
    assert!(get.contains("\nlocation\n") && !get.contains("/t/body"));
    assert!(told(&request("POST", "http://a.org")).contains("data-binary = \"@/t/body\"\n"));
    assert!(told(&request("PUT", "ftp://a.org/x")).contains("upload-file = \"/t/body\"\n"));
    assert!(told(&request("DELETE", "http://a.org/x")).contains("request = \"DELETE\"\n"));
}

#[test]
fn url_15_nothing_in_a_value_becomes_another_setting() {
    let mut tricky = request("GET", "http://a.org/\"\noutput = \"/etc/x\\");
    tricky.headers = "X-One: 1\r\nX-Quote: \"q\"\n@/etc/passwd:\nnot a header\n".into();
    let told = told(&tricky);
    assert!(
        told.contains(r#"url = "http://a.org/\"\noutput%20=%20\"/etc/x\\""#),
        "{told}"
    );
    assert!(told.contains("header = \"X-One: 1\"\n"));
    assert!(told.contains(r#"header = "X-Quote: \"q\"""#));
    assert!(!told.contains("passwd") && !told.contains("not a header"));
    assert!(!told.lines().any(|l| l.starts_with("output")));
}

#[test]
fn url_13_what_went_wrong() {
    let moved = "HTTP/1.1 301 Moved\r\nLocation: /b\r\n\r\nHTTP/2 404 \r\nA: 1\r\n\r\n";
    assert_eq!(last_headers(moved), "HTTP/2 404 \nA: 1");
    assert_eq!(refusal("HTTP/2 404 \nA: 1"), "404");
    assert_eq!(refusal("HTTP/1.1 500 Server Error"), "500 Server Error");
    assert_eq!(refusal("HTTP/1.1 204 No Content"), "");
    assert_eq!(refusal("220 Welcome"), "");
    let words = "curl: (6) Could not resolve host: nowhere.invalid\n";
    assert_eq!(
        curl_problem(words, Some(6)),
        "Could not resolve host: nowhere.invalid"
    );
    assert_eq!(curl_problem("", Some(7)), "curl ended with 7");
}

#[test]
fn url_14_without_curl_the_result_says_so() {
    let reply = Web::with_program("no such curl xyz").request(&request("GET", "http://a.org"));
    assert!(
        reply.problem.starts_with("curl isn't installed"),
        "{}",
        reply.problem
    );
}

#[cfg(unix)]
#[test]
fn a_stand_in_for_curl_gets_the_settings_and_answers() {
    use std::os::unix::fs::PermissionsExt;
    let folder = PrivateFolder::new().unwrap();
    let program = folder.0.join("curl");
    // It answers with its arguments, its settings, and the data it was to send.
    let script = r#"#!/bin/sh
settings=$(cat)
value() { printf '%s\n' "$settings" | sed -n "s/^$1 = \"@*\(.*\)\"\$/\1/p"; }
printf 'HTTP/1.1 201 Created\r\nX-A: 1\r\n\r\n' > "$(value dump-header)"
printf '%s|%s|' "$*" "$(value url)"
cat "$(value data-binary)"
"#;
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
    let mut post = request("POST", "http://me:secret@a.org/");
    post.data = b"a=1&b=\x00\xff".to_vec();
    let reply = Web::with_program(&program).request(&post);
    assert_eq!(reply.problem, "");
    assert_eq!(reply.headers, "HTTP/1.1 201 Created\nX-A: 1");
    let expected = b"-q --config -|http://me:secret@a.org/|a=1&b=\x00\xff".to_vec();
    assert_eq!(reply.body, expected);
    let folder = folder.0.clone();
    assert!(folder.exists());
}
