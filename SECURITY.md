# Security policy

## Supported versions

Security fixes target the latest published major version. Users should reproduce issues against
the newest release before reporting them.

## Reporting a vulnerability

Use GitHub's private vulnerability reporting for this repository. Do not open a public issue for a
suspected vulnerability. Include the affected version, a minimal reproducer, impact, and any known
workaround. The maintainer aims to acknowledge a report within seven days and will coordinate a
fix and disclosure schedule with the reporter; complex reports may take longer to resolve.

This crate performs pure in-memory calculations: it contains no network access, file I/O, `unsafe`
code, or secret handling. Dependency advisories and licenses are checked in scheduled CI.

## Cryptographic inventory

Maintained in accordance with [`spec/post-quantum-cryptography/index.md`](spec/post-quantum-cryptography/index.md).

`public-value` is a pure calculation library whose only direct runtime dependencies are
`rusty-money`, `rust_decimal`, and `rust_decimal_macros`. It contains no TLS, HTTP, SSH, database
driver, key management, signing, or cryptographic primitives.

| Use | Library / primitive | Status |
| --- | --- | --- |
| TLS, HTTP, SSH, database transport | None | Not present in this crate |
| Key exchange, signatures, encryption, hashing | None | Not present in this crate |

Enforcement and boundaries:

- **Inventory check (Rule 11):** `bin/ci` inspects `cargo tree --edges normal --prefix none` and
  fails if an unexpected cryptographic dependency (`ring`, `rustls`, `openssl`, `openssl-sys`,
  `native-tls`, `ml-kem`, `ml-dsa`, `oqs`, `libcrux`) enters the runtime dependency tree without
  updating this inventory.
- **Provider ban:** `deny.toml` explicitly denies `ring` so a future dependency cannot silently
  pull in a classical-only TLS crypto provider.
- **No compliance claim (Rule 12):** Because this library performs no cryptography itself, this
  document makes no claim about any consuming application or deployment being post-quantum safe or
  compliant. Applications that transport or store data alongside calculations from this crate remain
  responsible for their own cryptographic inventory, TLS configuration, and verification.
