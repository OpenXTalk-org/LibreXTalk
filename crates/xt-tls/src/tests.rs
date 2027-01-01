//! Both ends of a connection in memory: ours, and a server with a
//! certificate made for these tests, whose root no system trusts.

use super::*;

const ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/test-certificates/root.pem"
);

fn server() -> Secure {
    let key = ROOT.replace("root.pem", "server-key.pem");
    let server = Server::new(&ROOT.replace("root.pem", "server.pem"), &key);
    server.unwrap().accept().unwrap()
}

/// Both ends, once they agreed, which takes each of them some messages.
fn connect(options: &Options) -> Result<(Secure, Secure), String> {
    let (mut ours, mut theirs) = (Secure::new(options)?, server());
    while ours.is_starting() || theirs.is_starting() {
        // An error here is ours, told to the server.
        let _ = theirs.received(&ours.take_outgoing());
        assert!(ours.received(&theirs.take_outgoing())?.is_empty());
    }
    assert!(ours.received(&theirs.take_outgoing())?.is_empty());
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
    assert!(theirs.received(&sent).unwrap() == text);
    let out = theirs.sending(b"and back").unwrap();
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
    let said = Server::new("/none/such.pem", "/none/key.pem").err();
    assert!(said.unwrap().starts_with("can't read /none/such.pem"));
}
