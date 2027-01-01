//! Secure (TLS) connections for sockets (SCK-3).
//!
//! It has no socket of its own: it turns what came from the network into
//! what was sent, and what is to be sent into what goes on the network. The
//! caller moves the bytes, so its reading thread stays as it is for a plain
//! socket, and the tests need no network.

use std::fmt;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::WebPkiServerVerifier;
use rustls::crypto::{aws_lc_rs, CryptoProvider};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, ClientConnection, Connection, DigitallySignedStruct, Error, RootCertStore,
    ServerConfig, ServerConnection, SignatureScheme,
};

/// How to make a connection secure.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Check that the other side is who it says.
    pub verify: bool,
    /// The name its certificate must have.
    pub host: String,
    /// Files, or folders of files, with certificates to trust besides the
    /// system's.
    pub trusted: Vec<String>,
    /// This side's own certificate and its key, files; empty for none.
    pub certificate: String,
    pub key: String,
}

/// What a server shows to those who connect (SCK-7): its certificate, read
/// once for all of them.
#[derive(Clone)]
pub struct Server {
    config: Arc<ServerConfig>,
}

impl Server {
    /// `certificate` and `key` are files, as in [`Options`].
    pub fn new(certificate: &str, key: &str) -> Result<Self, String> {
        let (chain, key) = own_certificate(certificate, key)?;
        let config = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .with_no_client_auth()
            .with_single_cert(chain, key)
            .map_err(|e| e.to_string())?;
        Ok(Server {
            config: Arc::new(config),
        })
    }

    /// This side of a connection someone opened to it.
    pub fn accept(&self) -> Result<Secure, String> {
        let connection =
            ServerConnection::new(Arc::clone(&self.config)).map_err(|e| e.to_string())?;
        Ok(Secure {
            connection: connection.into(),
        })
    }
}

fn own_certificate(
    certificate: &str,
    key: &str,
) -> Result<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>), String> {
    let chain = certificates(Path::new(certificate))?;
    let key =
        PrivateKeyDer::from_pem_file(key).map_err(|e| format!("can't read the key {key}: {e}"))?;
    Ok((chain, key))
}

/// One end of a secure connection.
pub struct Secure {
    connection: Connection,
}

impl Secure {
    /// Before anything was sent: `take_outgoing` has the first message.
    pub fn new(options: &Options) -> Result<Self, String> {
        let provider = Arc::new(aws_lc_rs::default_provider());
        let name = server_name(&options.host)?;
        let verifier = Verifier::new(options, &provider)?;
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(verifier));
        let config = if options.certificate.is_empty() {
            config.with_no_client_auth()
        } else {
            let (chain, key) = own_certificate(&options.certificate, &options.key)?;
            config
                .with_client_auth_cert(chain, key)
                .map_err(|e| e.to_string())?
        };
        let connection =
            ClientConnection::new(Arc::new(config), name).map_err(|e| e.to_string())?;
        Ok(Secure {
            connection: connection.into(),
        })
    }

    /// Are both sides still agreeing on how to go on?
    pub fn is_starting(&self) -> bool {
        self.connection.is_handshaking()
    }

    /// Bytes came from the network: the text they hold, which may be none.
    /// After this there may be something to send.
    pub fn received(&mut self, mut bytes: &[u8]) -> Result<Vec<u8>, String> {
        let mut plain = Vec::new();
        while !bytes.is_empty() {
            self.connection
                .read_tls(&mut bytes)
                .map_err(|e| e.to_string())?;
            let state = self
                .connection
                .process_new_packets()
                .map_err(|e| reason(&e))?;
            let mut part = vec![0; state.plaintext_bytes_to_read()];
            self.connection
                .reader()
                .read_exact(&mut part)
                .map_err(|e| e.to_string())?;
            plain.append(&mut part);
        }
        Ok(plain)
    }

    /// What `text` is on the network.
    pub fn sending(&mut self, text: &[u8]) -> Result<Vec<u8>, String> {
        let mut out = self.take_outgoing();
        // A piece at a time: it holds only so much.
        for piece in text.chunks(16 * 1024) {
            self.connection
                .writer()
                .write_all(piece)
                .map_err(|e| e.to_string())?;
            out.append(&mut self.take_outgoing());
        }
        Ok(out)
    }

    /// The protocol's own messages, to be sent now.
    pub fn take_outgoing(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        while self.connection.wants_write() {
            // Writing to memory doesn't fail.
            if self.connection.write_tls(&mut out).is_err() {
                break;
            }
        }
        out
    }

    /// The goodbye, which tells the other side that nothing was cut off.
    pub fn closing(&mut self) -> Vec<u8> {
        self.connection.send_close_notify();
        self.take_outgoing()
    }
}

/// In plain words where a person can do something about it.
fn reason(error: &Error) -> String {
    match error {
        Error::InvalidCertificate(why) => {
            format!("the certificate could not be verified: {why}")
        }
        other => other.to_string(),
    }
}

fn server_name(host: &str) -> Result<ServerName<'static>, String> {
    // An IPv6 address comes in brackets.
    let host = host.trim_start_matches('[').trim_end_matches(']');
    ServerName::try_from(host.to_string()).map_err(|_| format!("\"{host}\" is not a host's name"))
}

/// The certificates in a file, or in every file of a folder.
fn certificates(path: &Path) -> Result<Vec<CertificateDer<'static>>, String> {
    let cannot = |why: &dyn fmt::Display| format!("can't read {}: {why}", path.display());
    if path.is_dir() {
        let mut all = Vec::new();
        for file in fs::read_dir(path).map_err(|e| cannot(&e))?.flatten() {
            // A folder may hold other files too.
            all.extend(certificates(&file.path()).unwrap_or_default());
        }
        return Ok(all);
    }
    let bytes = fs::read(path).map_err(|e| cannot(&e))?;
    let found: Result<Vec<_>, _> = CertificateDer::pem_slice_iter(&bytes).collect();
    match found {
        Ok(found) if !found.is_empty() => Ok(found),
        // Not text: the certificate itself.
        _ if bytes.first() == Some(&0x30) => Ok(vec![CertificateDer::from(bytes)]),
        Ok(_) => Err(cannot(&"it has no certificate")),
        Err(e) => Err(cannot(&e)),
    }
}

/// Asks the system whether a certificate can be trusted, and then the
/// certificates a script named.
#[derive(Debug)]
struct Verifier {
    provider: Arc<CryptoProvider>,
    /// Empty when nothing is to be verified.
    ways: Vec<Arc<dyn ServerCertVerifier>>,
}

impl Verifier {
    fn new(options: &Options, provider: &Arc<CryptoProvider>) -> Result<Self, String> {
        let mut ways: Vec<Arc<dyn ServerCertVerifier>> = Vec::new();
        if options.verify {
            let mut roots = RootCertStore::empty();
            for path in options.trusted.iter().filter(|p| !p.trim().is_empty()) {
                for one in certificates(Path::new(path.trim()))? {
                    roots.add(one).map_err(|e| format!("{path}: {e}"))?;
                }
            }
            if !roots.is_empty() {
                let own = WebPkiServerVerifier::builder_with_provider(
                    Arc::new(roots),
                    Arc::clone(provider),
                );
                ways.push(own.build().map_err(|e| e.to_string())?);
            }
            let system = rustls_platform_verifier::Verifier::new(Arc::clone(provider))
                .map_err(|e| e.to_string())?;
            ways.push(Arc::new(system));
        }
        Ok(Verifier {
            provider: Arc::clone(provider),
            ways,
        })
    }
}

impl ServerCertVerifier for Verifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        let mut outcome = Ok(ServerCertVerified::assertion());
        for way in &self.ways {
            outcome =
                way.verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now);
            if outcome.is_ok() {
                break;
            }
        }
        outcome
    }

    // That the other side holds the certificate's key is checked even
    // `without verification`.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let known = &self.provider.signature_verification_algorithms;
        rustls::crypto::verify_tls12_signature(message, cert, dss, known)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let known = &self.provider.signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, cert, dss, known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        let known = &self.provider.signature_verification_algorithms;
        known.supported_schemes()
    }
}

#[cfg(test)]
mod tests;
