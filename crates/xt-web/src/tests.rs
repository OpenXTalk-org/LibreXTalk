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
        file: String::new(),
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

/// A stand-in for curl, in a folder of its own.
#[cfg(unix)]
fn stand_in(script: &str) -> (PrivateFolder, Web) {
    use std::os::unix::fs::PermissionsExt;
    let folder = PrivateFolder::new().unwrap();
    let program = folder.0.join("curl");
    let start = r#"#!/bin/sh
settings=$(cat)
value() { printf '%s\n' "$settings" | sed -n "s/^$1 = \"@*\(.*\)\"\$/\1/p"; }
"#;
    // Another program writes it: Linux won't run a file that is open for
    // writing ("Text file busy"), and a program that another test starts at
    // that moment would keep our open file for a while.
    let mut writer = Command::new("sh")
        .args(["-c", "cat > \"$1\"", "sh"])
        .arg(&program)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = writer.stdin.take().unwrap();
    input
        .write_all(format!("{start}{script}").as_bytes())
        .unwrap();
    drop(input);
    assert!(writer.wait().unwrap().success());
    fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
    let web = Web::with_program(&program);
    (folder, web)
}

#[cfg(unix)]
#[test]
fn a_stand_in_for_curl_gets_the_settings_and_answers() {
    // It answers with its arguments, its settings, and the data it was to send.
    let (_folder, web) = stand_in(
        r#"printf 'HTTP/1.1 201 Created\r\nX-A: 1\r\n\r\n' > "$(value dump-header)"
printf '%s|%s|' "$*" "$(value url)"
cat "$(value data-binary)"
"#,
    );
    let mut post = request("POST", "http://me:secret@a.org/");
    post.data = b"a=1&b=\x00\xff".to_vec();
    let reply = web.request(&post);
    assert_eq!(reply.problem, "");
    assert_eq!(reply.headers, "HTTP/1.1 201 Created\nX-A: 1");
    let expected = b"-q --config -|http://me:secret@a.org/|a=1&b=\x00\xff".to_vec();
    assert_eq!(reply.body, expected);
}

#[cfg(unix)]
fn wait_for(background: &mut Background) -> Vec<(u64, WebNews)> {
    let end = Instant::now() + Duration::from_secs(20);
    let mut all = Vec::new();
    while background.is_busy() {
        assert!(Instant::now() < end, "still busy: {all:?}");
        all.extend(background.poll());
        thread::sleep(Duration::from_millis(5));
    }
    all
}

#[cfg(unix)]
#[test]
fn url_17_in_the_background_with_its_progress() {
    let (_folder, web) = stand_in(
        r#"printf 'HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\n' > "$(value dump-header)"
printf 'abc'; sleep 0.4; printf 'def'
"#,
    );
    let mut background = Background::new(web);
    background.start(7, &request("GET", "http://a.org/"));
    let news = wait_for(&mut background);
    let first = WebNews::Loading {
        got: 3,
        total: Some(6),
    };
    assert_eq!(news.first(), Some(&(7, first)));
    let Some((7, WebNews::Done(reply))) = news.last() else {
        panic!("{news:?}");
    };
    assert_eq!(
        (reply.problem.as_str(), reply.body.as_slice()),
        ("", &b"abcdef"[..])
    );
}

#[cfg(unix)]
#[test]
fn url_18_stopping_ends_the_curl() {
    let (folder, web) = stand_in("echo $$ > \"$0.pid\"; exec sleep 30\n");
    let mut background = Background::new(web);
    background.start(1, &request("GET", "http://a.org/"));
    let pid = folder.0.join("curl.pid");
    let end = Instant::now() + Duration::from_secs(20);
    while fs::read_to_string(&pid)
        .unwrap_or_default()
        .trim()
        .is_empty()
    {
        assert!(Instant::now() < end, "it never started");
        thread::sleep(Duration::from_millis(5));
    }
    background.stop(1);
    assert!(!background.is_busy());
    let pid = fs::read_to_string(&pid).unwrap();
    let alive = || {
        let asked = Command::new("kill").args(["-0", pid.trim()]).output();
        asked.unwrap().status.success()
    };
    while alive() {
        assert!(Instant::now() < end, "it still runs");
        thread::sleep(Duration::from_millis(5));
    }
    assert!(background.poll().is_empty());
}

#[cfg(unix)]
#[test]
fn url_19_a_download_replaces_the_file_only_when_it_is_all_there() {
    let (folder, web) = stand_in(
        r#"case "$(value url)" in
*none) printf 'HTTP/1.1 404 Not Found\r\n\r\n' > "$(value dump-header)"; printf 'no' ;;
*) printf 'new' ;;
esac
"#,
    );
    let file = folder.0.join("kept.txt");
    fs::write(&file, "old").unwrap();
    let mut get = request("GET", "http://a.org/none");
    get.file = file.to_string_lossy().into_owned();
    assert_eq!(web.request(&get).problem, "404 Not Found");
    assert_eq!(fs::read_to_string(&file).unwrap(), "old");
    get.url = "http://a.org/there".into();
    assert_eq!(web.request(&get), WebReply::default());
    assert_eq!(fs::read_to_string(&file).unwrap(), "new");
    assert!(!folder.0.join("kept.txt.download").exists());
    // Sending from a file that isn't there is a problem of its own.
    let mut put = request("PUT", "http://a.org/up");
    put.file = "/no such folder/x".into();
    assert!(web.request(&put).problem.contains("/no such folder/x"));
}
