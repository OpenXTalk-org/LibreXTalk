//! Web addresses in the background (URL-17 to URL-20): `load url`, and the
//! words of OpenXTalk's Internet library that go with it.
//!
//! The engine keeps the list of what is loading and what has come, and sends
//! the messages. The host only does the requests ([`Host::web_start`]) and
//! tells what became of them ([`WebNews`]), so no script has to keep asking.

use super::*;
use crate::web::WebNews;

/// One address, loading or loaded.
struct Load {
    id: u64,
    url: String,
    /// Kept for `url` when it has come: `load`, not the commands for files.
    cached: bool,
    uploads: bool,
    /// What `the URLStatus` says.
    status: String,
    body: Vec<u8>,
    /// What `libURLErrorData` says.
    error: String,
    /// The object and message to tell when it is done.
    callback: Option<(ObjId, String)>,
}

#[derive(Default)]
pub(super) struct Internet {
    last: u64,
    loads: Vec<Load>,
    /// `libURLSetStatusCallback`: the message, and the object if given.
    status_callback: Option<(String, Option<ObjId>)>,
    sent_headers: String,
    received_headers: String,
}

// Our names are OpenXTalk's without `lib` (maintainer, 2026-12-26), and
// those with it are synonyms: see `own_name`.
const FUNCTIONS: [&str; 6] = [
    "urlstatus",
    "cachedurl",
    "cachedurls",
    "urlerrordata",
    "urllasthttpheaders",
    "urllastrhheaders",
];
const COMMANDS: [&str; 6] = [
    "load",
    "unload",
    "urldownloadtofile",
    "urlftpupload",
    "urlftpuploadfile",
    "urlsetstatuscallback",
];

/// `libURLDownloadToFile` is `urlDownloadToFile`.
fn own_name(name: &str) -> String {
    let name = name.to_lowercase();
    match name.strip_prefix("lib") {
        Some(own) if own.starts_with("url") => own.to_string(),
        _ => name,
    }
}

/// Is it one of the library's functions, or commands?
pub(super) fn has(name: &str, function: bool) -> bool {
    let names = if function { &FUNCTIONS } else { &COMMANDS };
    names.contains(&own_name(name).as_str())
}

/// What a request is for.
struct Order {
    url: String,
    data: Vec<u8>,
    file: String,
    cached: bool,
    uploads: bool,
    message: String,
}

impl Interpreter {
    /// The library's functions and commands, found after a script's own
    /// handlers of the same names, so a stack can replace any of them.
    pub(super) fn internet_call(
        &mut self,
        name: &str,
        args: &[Value],
        wants_value: bool,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        let arg = |n: usize| args.get(n).map(|v| v.text().trim().to_string());
        let arg = |n| arg(n).unwrap_or_default();
        let name = own_name(name);
        // A script may ask again and again in a loop, with no wait.
        self.take_web_news(host);
        if wants_value {
            let value = match name.as_str() {
                "urlstatus" => self.find_load(&arg(0)).map(|l| l.status.clone()),
                "cachedurls" | "cachedurl" => Some(self.cached_urls()),
                "urlerrordata" => self.find_load(&arg(0)).map(|l| l.error.clone()),
                "urllasthttpheaders" => Some(self.internet.sent_headers.clone()),
                "urllastrhheaders" => Some(self.internet.received_headers.clone()),
                _ => return Ok(()),
            };
            self.push(value.unwrap_or_default());
            return Ok(());
        }
        let mut order = Order {
            url: arg(0),
            data: Vec::new(),
            file: String::new(),
            cached: false,
            uploads: false,
            message: String::new(),
        };
        match name.as_str() {
            "load" => {
                order.cached = true;
                order.message = arg(1);
            }
            "urldownloadtofile" => {
                order.file = arg(1);
                order.message = arg(2);
            }
            // `libURLftpUpload <value>, <url> [, <message>]`
            "urlftpupload" | "urlftpuploadfile" => {
                order.url = arg(1);
                order.uploads = true;
                order.message = arg(2);
                if name == "urlftpupload" {
                    order.data = args
                        .first()
                        .map(|v| v.bytes().into_owned())
                        .unwrap_or_default();
                } else {
                    order.file = arg(0);
                }
            }
            "unload" => {
                self.unload_url(&order.url, host);
                return Ok(());
            }
            "urlsetstatuscallback" => {
                let object = match arg(1).as_str() {
                    "" => None,
                    reference => Some(self.world.lookup_ref(reference)?),
                };
                self.internet.status_callback = (!order.url.is_empty()).then(|| (arg(0), object));
                return Ok(());
            }
            _ => return Ok(()),
        }
        self.start_load(order, name != "load", host)
    }

    fn find_load(&self, url: &str) -> Option<&Load> {
        self.internet.loads.iter().find(|l| l.url == url)
    }

    fn cached_urls(&self) -> String {
        let cached = self.internet.loads.iter().filter(|l| l.status == "cached");
        cached
            .map(|l| l.url.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// What `load` has kept of this address (URL-17).
    pub(super) fn cached_url(&self, url: &str) -> Option<Vec<u8>> {
        let load = self.find_load(url.trim())?;
        (load.status == "cached").then(|| load.body.clone())
    }

    pub(super) fn note_web_headers(&mut self, sent: Option<&str>, received: Option<&str>) {
        if let Some(sent) = sent {
            self.internet.sent_headers = sent.to_string();
        }
        if let Some(received) = received {
            self.internet.received_headers = received.to_string();
        }
    }

    fn start_load(
        &mut self,
        mut order: Order,
        uses_file: bool,
        host: &mut dyn Host,
    ) -> Result<(), XtError> {
        let (scheme, path) = url_parts(&order.url)?;
        if !is_web_scheme(scheme) {
            return Err(XtError::new(format!(
                "Only a web address can be loaded, and \"{}\" isn't one",
                order.url
            )));
        }
        self.require_url(scheme, path, host)?;
        if uses_file && !order.file.is_empty() {
            order.file = self.resolve_path(&order.file, host);
            self.require_url("file", &order.file, host)?;
        }
        let owner = self.event_owner();
        let callback = match self.world.lookup_ref(&owner) {
            Ok(id) if !order.message.is_empty() => Some((id, order.message.clone())),
            _ => None,
        };
        let now = self.find_load(&order.url).map(|l| l.status.clone());
        match now.as_deref() {
            // Here already: the message comes all the same.
            Some("cached") if order.cached => {
                self.result = Value::default();
                self.tell(callback, &order.url, "cached");
                return Ok(());
            }
            Some("requested") => return self.still_loading(),
            Some(s) if s.starts_with("loading") => return self.still_loading(),
            _ => {}
        }
        let hint = |name| self.hints.get(name).cloned().unwrap_or_default();
        let request = WebRequest {
            method: if order.uploads { "PUT" } else { "GET" }.to_string(),
            url: order.url.clone(),
            headers: hint("httpheaders"),
            data: order.data,
            timeout: hint("sockettimeoutinterval").parse().unwrap_or(10_000),
            file: order.file,
        };
        self.note_web_headers(Some(&request.headers), None);
        self.internet.last += 1;
        let id = self.internet.last;
        self.internet.loads.retain(|l| l.url != order.url);
        self.internet.loads.push(Load {
            id,
            url: order.url,
            cached: order.cached,
            uploads: order.uploads,
            status: "requested".to_string(),
            body: Vec::new(),
            error: String::new(),
            callback,
        });
        self.result = Value::default();
        // One that can't even start has failed, as one that fails later.
        if let Err(e) = host.web_start(id, &request) {
            self.web_news(
                id,
                WebNews::Done(WebReply {
                    problem: e.message,
                    ..WebReply::default()
                }),
            );
        }
        Ok(())
    }

    fn still_loading(&mut self) -> Result<(), XtError> {
        self.result = Value::from("error Previous request not completed");
        Ok(())
    }

    /// `unload url` (URL-18): forget what came, or stop what is coming.
    fn unload_url(&mut self, url: &str, host: &mut dyn Host) {
        let Some(at) = self.internet.loads.iter().position(|l| l.url == url) else {
            self.result = Value::from("can't find url");
            return;
        };
        let load = self.internet.loads.remove(at);
        if load.status == "requested" || load.status.starts_with("loading") {
            host.web_stop(load.id);
        }
        self.result = Value::default();
    }

    pub(super) fn take_web_news(&mut self, host: &mut dyn Host) {
        for (id, news) in host.poll_web() {
            self.web_news(id, news);
        }
    }

    /// What became of a request a host was given with `Host::web_start`. The
    /// host then calls `run`, which sends the messages. News of one that was
    /// unloaded since is dropped.
    pub fn web_news(&mut self, id: u64, news: WebNews) {
        let Some(at) = self.internet.loads.iter().position(|l| l.id == id) else {
            return;
        };
        let mut headers = None;
        let load = &mut self.internet.loads[at];
        match news {
            WebNews::Loading { got, total } => {
                let total = total.map(|n| n.to_string()).unwrap_or_default();
                load.status = format!("loading,{got},{total}");
            }
            WebNews::Done(reply) => {
                headers = Some(reply.headers);
                if reply.problem.is_empty() {
                    load.status = match (load.uploads, load.cached) {
                        (true, _) => "uploaded",
                        (_, true) => "cached",
                        _ => "downloaded",
                    }
                    .to_string();
                    load.body = reply.body;
                } else {
                    let late = reply.problem.to_lowercase().contains("timed out");
                    load.status = if late { "timeout" } else { "error" }.to_string();
                    load.error = format!("error {}", reply.problem);
                    if !reply.body.is_empty() {
                        load.error.push('\n');
                        load.error.push_str(&String::from_utf8_lossy(&reply.body));
                    }
                }
            }
        }
        let (url, status) = (load.url.clone(), load.status.clone());
        let callback = headers.is_some().then(|| load.callback.take()).flatten();
        self.note_web_headers(None, headers.as_deref());
        if let Some((message, object)) = self.internet.status_callback.clone() {
            // Without an object, for a frontscript, backscript, or library.
            if let Some(target) = object.or(self.world.current_card) {
                self.tell(Some((target, message)), &url, &status);
            }
        }
        self.tell(callback, &url, &status);
    }

    /// Send a message about an address as soon as nothing else runs.
    fn tell(&mut self, callback: Option<(ObjId, String)>, url: &str, status: &str) {
        let Some((target, message)) = callback else {
            return;
        };
        let id = self.next_timer;
        self.next_timer += 1;
        self.timers.push(Timer {
            id,
            due: Duration::ZERO,
            target,
            message,
            args: vec![Value::from(url), Value::from(status)],
            text: None,
        });
    }
}
