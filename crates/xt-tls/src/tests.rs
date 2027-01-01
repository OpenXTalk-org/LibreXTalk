//! Both ends of a connection in memory: ours, and a server with a
//! certificate made for these tests, whose root no system trusts.

use super::*;
use rustls::{ServerConfig, ServerConnection};

const ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/test-certificates/root.pem"
);

fn server() -> ServerConnection {
    let chain = CertificateDer::pem_slice_iter(include_bytes!("test-certificates/server.pem"));
    let key = PrivateKeyDer::from_pem_slice(include_bytes!("test-certificates/server-key.pem"));
    let config = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(chain.map(Result::unwrap).collect(), key.unwrap())
        .unwrap();
    ServerConnection::new(Arc::new(config)).unwrap()
}

/// Give the server these bytes: what it reads in them, and what it answers.
fn serve(server: &mut ServerConnection, mut bytes: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let (mut text, mut out) = (Vec::new(), Vec::new());
    while !bytes.is_empty() {
        server.read_tls(&mut bytes).unwrap();
        // An error here is ours, told to the server.
        let Ok(state) = server.process_new_packets() else {
            break;
        };
        let mut part = vec![0; state.plaintext_bytes_to_read()];
        server.reader().read_exact(&mut part).unwrap();
        text.extend(part);
    }
    while server.wants_write() {
        server.write_tls(&mut out).unwrap();
    }
    (text, out)
}

fn connect(options: &Options) -> Result<(Secure, ServerConnection), String> {
    let (mut ours, mut theirs) = (Secure::new(options)?, server());
    while ours.is_starting() {
        let out = ours.take_outgoing();
        let (_, answer) = serve(&mut theirs, &out);
        ours.received(&answer)?;
    }
    let out = ours.take_outgoing();
    // The server's own last words, which hold no text.
    let (_, answer) = serve(&mut theirs, &out);
    assert!(ours.received(&answer)?.is_empty());
    Ok((ours, theirs))
}

fn options(host: &str, trusted: &[&str]) -> Options {
    Options {
        verify: true,
        host: host.to_string(),
        trusted: trusted.iter().map(|t| t.to_string()).collect(),
        ..Options::default()
    }
}

#[test]
fn text_goes_both_ways_and_is_not_readable_between() {
    let (mut ours, mut theirs) = connect(&options("test.example", &[ROOT])).unwrap();
    // More than it holds at once.
    let text = b"a secret. ".repeat(30_000);
    let sent = ours.sending(&text).unwrap();
    assert!(!sent.windows(8).any(|w| w == b"a secret"));
    let (got, _) = serve(&mut theirs, &sent);
    assert!(got == text);
    theirs.writer().write_all(b"and back").unwrap();
    let (_, out) = serve(&mut theirs, &[]);
    // In pieces, as the network may bring it.
    let (first, rest) = out.split_at(5);
    assert_eq!(ours.received(first).unwrap(), b"");
    assert_eq!(ours.received(rest).unwrap(), b"and back");
    assert!(!ours.closing().is_empty());
}

#[test]
fn a_certificate_must_be_trusted_and_have_the_name() {
    let fails = |o: &Options| connect(o).err().unwrap_or_default();
    // No system trusts it; a script may, by its file or folder.
    let said = fails(&options("test.example", &[]));
    assert!(said.contains("could not be verified"), "{said}");
    let folder = ROOT.strip_suffix("root.pem").unwrap();
    assert!(connect(&options("test.example", &[folder])).is_ok());
    assert!(connect(&options("127.0.0.1", &[ROOT])).is_ok());
    let said = fails(&options("other.example", &[ROOT]));
    assert!(said.contains("could not be verified"), "{said}");
    // Or ask for no check.
    let unchecked = Options {
        verify: false,
        ..options("other.example", &[])
    };
    assert!(connect(&unchecked).is_ok());
}

#[test]
fn what_cannot_be_read_is_said() {
    let fails = |o: &Options| Secure::new(o).err().unwrap_or_default();
    let said = fails(&options("test.example", &["/none/such.pem"]));
    assert!(said.starts_with("can't read /none/such.pem"), "{said}");
    let said = fails(&options("not a name", &[]));
    assert_eq!(said, "\"not a name\" is not a host's name");
}
