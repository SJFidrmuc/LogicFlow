# Signatures and certificates

[Česky](podpisy.md) · **English**

Since **0.5.0** (unreleased). Description of the formats read and written by the `logicflow-podpis` library: the **certificate** `.lfcert`, the **list of revoked keys** `odvolane.json` and the **key fingerprint**. Design and reasons: `claude/podepisovani-navrh.md` in the project plan; creating the root keys: [LogicFlow-klice](https://github.com/SJFidrmuc/LogicFlow-klice/blob/main/docs/postup-korenove-klice.md).

## Signature and keys

- A signature is **Ed25519 (the Curve25519 elliptic curve) in the Minisign format** with **prehashed content** (the Minisign default, `minisign -S`). The older form without prehashing (`-l`) is **rejected** by the program. Anyone can verify a signature without LogicFlow with `minisign -V`.
- A **public key** is a line `RWQ…` (Base64 of 2 bytes `Ed`, 8 bytes of key ID and 32 bytes of key), either bare or as a `.pub` file with an `untrusted comment:` line.
- The **key ID** is those 8 bytes as 16 upper-case hexadecimal digits (`E33AC04A69819E93`). It is used to find the key; it proves nothing by itself.
- The **key fingerprint** is for comparing by eye: `LF-XXXX-XXXX-XXXX-XXXX-XXXX`. It is the first 100 bits of the SHA-256 of the bytes `LogicFlow otisk klice v1` + `0x00` + the 32 key bytes, written with the alphabet `ABCDEFGHJKLMNPQRSTUVWXYZ23456789` (no easily confused characters), 5 bits per character. It is long enough that no other key with the same fingerprint can be made. Example: the key `RWTjOsBKaYGek+Lwl2RgEt6ropqKU/ZqD7nw+7y+7ICBRb/czDI1TL84` has the ID `E33AC04A69819E93` and the fingerprint `LF-DHDR-S8RT-HXP6-YPGE-UGRV`.

## What is signed: canonical JSON

Both the certificate and the revocation list are JSON documents that carry their signature in the **`podpis`** field (the Minisign signature text including the comment lines). What is signed is the **canonical form of the document without the top-level `podpis` field**:

- object keys sorted by bytes (UTF-8), no spaces or line breaks outside strings;
- strings written as `serde_json` does (quotes, `\"`, `\\`, `\n`, `\r`, `\t`, `\b`, `\f`, other control characters as `\u00XX`, all other characters directly);
- integers only; **decimal numbers are rejected** (their form differs between libraries);
- arrays keep their order.

Saving the file with indentation or in a different key order does not break the signature. **Unknown fields** from newer versions are included in the signed form, so they cannot be removed or added without invalidating the signature.

## Certificate `.lfcert`

The **root key**'s confirmation that a public key belongs to a publisher.

| Field | Type | Meaning |
| --- | --- | --- |
| `format` | integer | format version, now `1`; a higher version is rejected |
| `type` | text | always `logicflow-certificate` |
| `id` | text | key ID; must match the key in the `klic` field |
| `algoritmus` | text, optional | key algorithm; the default and only known one is `ed25519`, an unknown one is rejected (a reserve for later extension) |
| `klic` | text | public key `RWQ…` |
| `jmeno` | text | publisher name (with title for a teacher) |
| `skola` | text, optional | school or organisation |
| `email` | text, optional | e-mail; only with consent to publication |
| `role` | text | `vydani` (signs releases and libraries from GitHub), `knihovna-obvodu` (online circuit library), `ucitel` (teacher) |
| `platnost_od` | date `YYYY-MM-DD` | first day of validity |
| `platnost_do` | date `YYYY-MM-DD` | last day of validity; 3 years for a teacher |
| `podpis` | text | root key signature |

```json
{
  "format": 1,
  "type": "logicflow-certificate",
  "id": "E33AC04A69819E93",
  "klic": "RWTjOsBKaYGek+Lwl2RgEt6ropqKU/ZqD7nw+7y+7ICBRb/czDI1TL84",
  "jmeno": "LogicFlow – klíč vydání",
  "role": "vydani",
  "platnost_od": "2026-12-04",
  "platnost_do": "2029-12-04",
  "podpis": "untrusted comment: …\nRUQ…\ntrusted comment: …\n…"
}
```

## The revocation list `odvolane.json`

Signed by the root key, in the repository as `klice/odvolane.json`.

| Field | Type | Meaning |
| --- | --- | --- |
| `format` | integer | format version, now `1` |
| `type` | text | always `logicflow-revocations` |
| `aktualizovano` | date | the day the list is current at; the program does not accept a list older than the one it already knows |
| `klice` | array | records `{ "id": …, "datum": …, "neplatne_od": …, "duvod": … }`; `neplatne_od` is optional (default `datum`), the reason is public, without personal data |
| `podpis` | text | root key signature |

## How verification works

1. **Certificate:** `id` matches the key, `platnost_od` ≤ `platnost_do`, the verification day lies within the validity and the signature matches one of the trusted **root keys** (the main and the backup one, built into the program).
2. **Revocation:** a revoked key is not valid **from the day `neplatne_od`** (the revocation day by default). Signatures from before that day stay valid, as in ordinary PKI. When a key is compromised, the author sets `neplatne_od` to the earliest possible day of the leak (at earliest the start of the certificate's validity, which invalidates every signature).
3. **Role:** the role from the certificate must be among the roles allowed for the purpose (for example `latest.json` only `vydani`).
4. **Data signature:** the Minisign signature matches the key from the certificate, including the trusted comment.

The day the certificate's validity is judged at is today for news (update check), and for older signatures the **signing day** from the `timestamp:` in the trusted comment. It is the signer's claim: a leaked key could set the date backwards. That is why `neplatne_od` is set to the earliest possible day of the leak when a key is compromised; for an ordinary revocation (a teacher leaving, a key lost without a leak) this is not needed.
