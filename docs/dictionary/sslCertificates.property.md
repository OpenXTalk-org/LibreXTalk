---
name: sslCertificates
type: property
layer: engine, host
status: built
synonyms:
rules: SCK-3
compat: LiveCode, OpenXTalk
platforms: macOS, Windows, Linux, Unix
---

# sslCertificates

Certificates to trust for secure sockets, besides the ones the system trusts.

## Syntax

```syntax
set the sslCertificates to <paths>
```

## Description

One file or folder a line. A file holds one certificate or more, as text (PEM) or a single one in binary form (DER); of a folder, every file with a certificate in it is used. It is empty at first, and then the system's own list decides.

Set it to reach a server whose certificate your own organization made. It is used by the secure sockets opened after it is set; `url` and `libURL` have their own ways.

## Examples

```xtalk norun
set the sslCertificates to "/Users/me/our-office.pem"
open secure socket to "files.office.example:443"
```

## Related

[`secure`](secure.command.md), [`open`](open.command.md)
