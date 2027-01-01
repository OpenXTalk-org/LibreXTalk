---
name: secure
type: command
layer: core syntax, host
status: built
synonyms:
rules: SCK-3, SCK-4
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# secure

Makes an open socket secure, so that nobody between can read or change what it carries.

## Syntax

```syntax
secure socket <socket> [without verification | with verification [for host <name>]] [using certificate <file> and key <file>]
```

## Description

Some protocols, mail among them, start in the open and then agree to go on in secret (TLS). What was written before goes as it was; everything after is encrypted. To be secure from the start, use `open secure socket`, which takes the same clauses.

The other computer shows a certificate, which must be one the system trusts (or [`the sslCertificates`](sslCertificates.property.md)) and must be for the name the socket was opened to. `for host` checks it for another name. `without verification` skips both checks: the data is encrypted, but you can't tell who reads it, so keep that for tests.

`using certificate ... and key ...` shows a certificate of your own, from PEM files, to servers that ask for one.

If it fails, the socket is closed, `the result` says why, and the object that opened the socket gets `socketError` with the socket and the reason.

## Examples

```xtalk norun
open socket to "mail.example.org:143"
read from socket "mail.example.org:143" until return
write "a1 STARTTLS" & crlf to socket "mail.example.org:143"
read from socket "mail.example.org:143" until return
secure socket "mail.example.org:143"
if the result is not empty then answer the result
```

## Related

[`open`](open.command.md), [`sslCertificates`](sslCertificates.property.md), [`write`](write.command.md)
