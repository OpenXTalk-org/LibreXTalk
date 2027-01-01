//! Web addresses (URL-12): one request and its answer, as they cross to the
//! library `web` outside the engine (FGN-1).
//!
//! The engine knows nothing of networks. `xt` and the native app answer with
//! the system's `curl` (the crate `xt-web`), a web page with the browser's
//! `fetch` (`web/fetch.mjs`), and another program may use what it likes.

use crate::error::XtError;
use crate::value::Value;

/// The library's name in a `ForeignCall`.
pub const LIBRARY: &str = "web";
/// Its one function. Its arguments are those of [`WebRequest`], in order.
pub const REQUEST: &str = "webRequest";

#[derive(Debug, Clone, PartialEq)]
pub struct WebRequest {
    /// `GET`, `POST`, `PUT`, or `DELETE`.
    pub method: String,
    pub url: String,
    /// The script's `httpHeaders`, a line each.
    pub headers: String,
    pub data: Vec<u8>,
    /// How long to try to reach the site, in milliseconds.
    pub timeout: u64,
    /// A file's path to send from, or to put what comes into, instead of
    /// `data` and the reply's body (URL-19). Empty for none.
    pub file: String,
}

impl WebRequest {
    pub fn to_args(&self) -> Vec<Value> {
        vec![
            Value::from(self.method.as_str()),
            Value::from(self.url.as_str()),
            Value::from(self.headers.as_str()),
            Value::from(self.data.clone()),
            Value::from(self.timeout.to_string()),
            Value::from(self.file.as_str()),
        ]
    }

    pub fn from_args(args: &[Value]) -> Result<WebRequest, XtError> {
        let [method, url, headers, data, timeout, file] = args else {
            return Err(XtError::new(format!(
                "{REQUEST} takes 6 arguments but got {}",
                args.len()
            )));
        };
        Ok(WebRequest {
            method: method.text().to_string(),
            url: url.text().to_string(),
            headers: headers.text().to_string(),
            data: data.bytes().into_owned(),
            timeout: timeout.text().trim().parse().unwrap_or(10_000),
            file: file.text().to_string(),
        })
    }
}

/// What came back. A site that answers "not found" has answered: that is a
/// reply with a problem, and a body.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebReply {
    /// Empty when it worked; otherwise what `the result` says after
    /// "error", such as `404 Not Found`.
    pub problem: String,
    /// The reply's headers, a line each, the status line first.
    pub headers: String,
    pub body: Vec<u8>,
}

impl WebReply {
    /// As one piece of data, since arrays don't cross (FGN-4): a line with
    /// the problem, a line with the headers' length in bytes, the headers,
    /// and the body.
    pub fn to_value(&self) -> Value {
        let problem = self.problem.replace(['\r', '\n'], " ");
        let mut bytes = format!("{problem}\n{}\n{}", self.headers.len(), self.headers).into_bytes();
        bytes.extend_from_slice(&self.body);
        Value::from(bytes)
    }

    pub fn from_value(value: &Value) -> Result<WebReply, XtError> {
        let bad = || XtError::new("The answer of the web library was garbled on its way");
        let bytes = value.bytes();
        let mut parts = bytes.splitn(3, |b| *b == b'\n');
        let mut part = || parts.next().ok_or_else(bad);
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        let problem = text(part()?);
        let length: usize = text(part()?).parse().map_err(|_| bad())?;
        let rest = part()?;
        let headers = rest.get(..length).ok_or_else(bad)?;
        Ok(WebReply {
            problem,
            headers: text(headers),
            body: rest[length..].to_vec(),
        })
    }
}

/// What has become of a request in the background (URL-17).
#[derive(Debug, Clone, PartialEq)]
pub enum WebNews {
    /// So much has come, of so much if the site says.
    Loading {
        got: u64,
        total: Option<u64>,
    },
    Done(WebReply),
}

/// Is this url's scheme one the `web` library answers for?
pub fn is_web_scheme(scheme: &str) -> bool {
    matches!(scheme, "http" | "https" | "ftp" | "ftps")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_and_a_reply_cross_unchanged() {
        let request = WebRequest {
            method: "POST".into(),
            url: "https://example.org/é".into(),
            headers: "A: 1\nB: 2".into(),
            data: vec![0, 200, 10, 13],
            timeout: 500,
            file: "/tmp/é".into(),
        };
        assert_eq!(WebRequest::from_args(&request.to_args()).unwrap(), request);
        assert!(WebRequest::from_args(&[]).is_err());
        let reply = WebReply {
            problem: "404 Not Found".into(),
            headers: "HTTP/1.1 404 Not Found\nA: é".into(),
            body: vec![10, 0, 255, 10],
        };
        assert_eq!(WebReply::from_value(&reply.to_value()).unwrap(), reply);
        for bad in ["", "x", "\n9\nabc", "\nx\nabc"] {
            assert!(WebReply::from_value(&Value::from(bad)).is_err(), "{bad:?}");
        }
    }
}
