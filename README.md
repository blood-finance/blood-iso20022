# `blood-iso20022`

> **Experimental / Pre-Alpha — Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Implements a strict, schema-ordered subset of five ISO 20022 message definitions (not a full rail certification suite for NPP, FedNow, SEPA Instant, or SWIFT CBPR+ `AppHdr` envelopes). Not audited and not intended for production real-money settlement yet.

**`blood-iso20022`** is a hardened, integer-exact, zero-capability (`caps: []`) ISO 20022 XML codec written in [Blood](https://github.com/anomalyco/blood).

## Supported Schemas & Features (`v0.1.0`)

- **Zero ambient capabilities (`caps: []`):** Pure wire codec with zero `.Net`, `.Fs`, `.Clock`, or `.Process` authority.
- **Invariant-preserving `Money` (zero floats):** Private fields constructed only through `Money.parse` or `Money.from_minor_units`, enforcing ISO 4217 decimal scales (`0`, `2`, `3`, `4` across a static 71-currency allowlist) and ISO 20022 `totalDigits = 18` (`MAX_ISO_MINOR_UNITS = 999_999_999_999_999_999`). Distinguishes `Error.InvalidCurrency` from `Error.UnsupportedCurrency`.
- **Hardened namespace-aware XML 1.0 parser:**
  - Hard-rejects `<!DOCTYPE`, `<!ENTITY`, `<!ELEMENT`, `<!ATTLIST` and custom `&entity;` expansion bombs
  - Enforces byte (`1 MiB`), nesting depth (`32`), node count (`16,384`), attribute count (`32/elem`), and QName length (`256`) limits
  - Resolves XML namespaces properly: `xmlns`/`xmlns:*` declarations and foreign-prefixed attributes (`f:Ccy`) can never shadow unqualified attributes (`Ccy`), and duplicate attributes or duplicate singleton elements are hard-rejected
  - Rejects mixed child elements inside simple-content fields, preserves whitespace around XML comments, validates XML 1.0 `Char` legality on both input and output, and decodes UTF-8 numeric character references (`&#...;` / `&#x...;`) up to `U+10FFFF`
- **Banking identifier & ISO 8601 validators:**
  - **ISO 13616 IBAN:** Country-specific length table, canonical check digits (`02..=98`), national BBAN character-class checks for major jurisdictions, and streaming mod-97 checksum; preserved explicitly via `AccountId { Iban | Other }`
  - **ISO 9362 BIC8/BIC11 (`BICFIDec2014Identifier`):** 4-character alphanumeric institution prefix + ISO 3166-1 alpha-2 country code + location/branch; supported alongside `<ClrSysMmbId><MmbId>` via `AgentId { Bic | ClrSysMmbId }`
  - **RFC 4122 UUIDv4 UETR**, **ISO 8601 calendar dates & datetimes**, and **syntax-only Australian BSB** (`validate_bsb` checks 6-digit `NNN-NNN`/`NNNNNN` shape only, not AusPayNet directory allocation)
- **Five ISO 20022 message definitions (schema-ordered serialization + multi-record parsing):**
  - `pacs.008.001.08` (`FIToFICstmrCdtTrf`) — multi-`CdtTrfTxInf`, `NbOfTxs` & optional `CtrlSum` verification, `SttlmMtd`, mandatory `ChrgBr`, XSD-ordered `CdtrAgt` before `Cdtr`/`CdtrAcct`, multi-`Ustrd`
  - `pacs.002.001.10` (`FIToFIPmtStsRpt`) — mandatory `OrgnlMsgNmId`, optional `GrpSts`, multi-`TxInfAndSts`, per-tx `OrgnlGrpInf`, full ISO status codes, validated `StsRsnInf` codes
  - `camt.053.001.08` (`BkToCstmrStmt`) — multi-`Stmt`, mandatory `<Bal>`, `<Sts><Cd>` (`BOOK`/`PDNG`/`INFO`), explicit `<RvslInd>`, mandatory `<BkTxCd>`, multi-`<TxDtls>`
  - `camt.054.001.08` (`BkToCstmrDbtCdtNtfctn`) — distinct `Camt054` type, parser, and serializer preserving `camt.054` namespace & semantics
  - `pain.001.001.09` (`CstmrCdtTrfInitn`) — multi-`PmtInf`, preserved `PmtMtd` (`TRF`/`CHK`/`TRA`), computed/verified `GrpHdr/NbOfTxs` and optional `CtrlSum`

## Install

```sh
blood pkg add github:blood-finance/blood-iso20022@v0.1.0
```

## Verification & Benchmarks

Measured on Apple Silicon (`macos-arm64`, Blood `0.0.26`, `-O3`):

```sh
blood check
blood lint
blood test
blood test --release --engine native
blood bench --samples 10 --min-ms 150
```

| Benchmark | Median | p95 | Peak RSS | Notes |
| :--- | ---: | ---: | ---: | :--- |
| `blood_iso20022.bench_parse_pacs008` | **5,333 ns/iter** | 5,793 ns/iter | 1.9 MiB | Full namespace-aware `pacs.008.001.08` XML parse + validation (~187k msgs/sec) |
| `blood_iso20022.bench_roundtrip_pacs008` | **10,550 ns/iter** | 10,638 ns/iter | 1.9 MiB | Full parse + XSD-ordered serialize + re-parse roundtrip (~95k roundtrips/sec) |

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
