# `blood-iso20022`

> **Experimental / Pre-Alpha — Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Implements a strict, schema-ordered subset of five ISO 20022 message definitions (rejecting unmodelled children and out-of-order schema elements with `Error.UnsupportedStructure`, rather than silently dropping data). Not a full rail certification suite for NPP, FedNow, SEPA Instant, or SWIFT CBPR+ `AppHdr` envelopes. Do not use for production real-money settlement yet.

**`blood-iso20022`** is a hardened, integer-exact, zero-capability (`caps: []`) ISO 20022 XML subset codec written in [Blood](https://github.com/anomalyco/blood).

## Supported Schemas, Guarantees & Subset Boundaries (`v0.1.0`)

- **Zero ambient capabilities (`caps: []`):** Pure wire codec with zero `.Net`, `.Fs`, `.Clock`, or `.Process` authority.
- **Invariant-preserving `Money` (zero floats):** Private fields constructed only through `Money.parse` or `Money.from_minor_units`, enforcing ISO 4217 decimal scales (`0`, `2`, `3`, `4` across a static 71-currency allowlist) and a conservative fixed-point minor-unit ceiling (`MAX_ISO_MINOR_UNITS = 999_999_999_999_999_999`, i.e., `10^18 - 1` minor units — slightly stricter than XSD `totalDigits = 18` for trailing zeros). Distinguishes `Error.InvalidCurrency` from `Error.UnsupportedCurrency`.
- **Hardened namespace-aware XML 1.0 parser:**
  - Hard-rejects `<!DOCTYPE`, `<!ENTITY`, `<!ELEMENT`, `<!ATTLIST` and custom `&entity;` expansion bombs
  - Enforces byte (`1 MiB`), nesting depth (`32`), node count (`16,384`), total lexical attribute/xmlns count (`32/elem`), and QName length (`256`) limits
  - Resolves XML namespaces properly: `xmlns`/`xmlns:*` declarations and foreign-prefixed attributes (`f:Ccy`) can never shadow unqualified attributes (`Ccy`); duplicate attributes and duplicate singletons are rejected
  - Validates every element-only ISO container strictly against its schema child sequence (rejecting unmodelled children, out-of-order elements, conflicting XSD choices, and non-whitespace character data)
  - Rejects mixed child elements inside leaf fields, preserves whitespace around comments, validates XML 1.0 `Char` legality on input and output, and decodes UTF-8 numeric character references (`&#...;` / `&#x...;`) up to `U+10FFFF`
- **Banking identifier & ISO 8601 validators:**
  - **ISO 13616 IBAN:** 77-country static length table, canonical check digits (`02..=98`), national BBAN character-class checks for major jurisdictions, and streaming mod-97 checksum; preserved via `AccountId { Iban | Other }`
  - **ISO 9362 BIC8/BIC11 (`BICFIDec2014Identifier`):** 4-character alphanumeric prefix + ISO 3166-1 alpha-2 country code (including SEPA overseas territories) + location/branch; supported alongside `<ClrSysMmbId><MmbId>` via `AgentId { Bic | ClrSysMmbId }` (mutually exclusive in this subset)
  - **RFC 4122 UUIDv4 UETR**, **ISO 8601 dates** (years `1900–9999`) & **W3C XSD datetimes** (timezone offsets bounded to `[-14:00, +14:00]`, up to 9 fractional digits), and **syntax-only Australian BSB** (`validate_bsb` checks 6-digit shape only)
  - Text length bounds check UTF-8 byte counts; optional `CtrlSum` is verified on parse (single currency scale) and omitted on serialize; `pacs.002` reason codes check 1..=4 uppercase alphanumeric syntax (`validate_external_code`).
- **Five ISO 20022 message definitions (schema-ordered serialization + strict-subset multi-record parsing):**
  - `pacs.008.001.08` (`FIToFICstmrCdtTrf`) — multi-`CdtTrfTxInf`, `NbOfTxs` & optional `CtrlSum` verification, `SttlmMtd`, mandatory `ChrgBr`, XSD-ordered `CdtrAgt` before `Cdtr`/`CdtrAcct`, multi-`Ustrd`
  - `pacs.002.001.10` (`FIToFIPmtStsRpt`) — single `OrgnlGrpInfAndSts` with mandatory `OrgnlMsgNmId`, context-checked `GrpSts` & `TxSts`, group-level and tx-level `StsRsnInf`, multi-`TxInfAndSts`, per-tx `OrgnlGrpInf`
  - `camt.053.001.08` (`BkToCstmrStmt`) — multi-`Stmt`, mandatory `<Bal>`, `<Sts><Cd>`, `<RvslInd>`, mandatory `<BkTxCd><Domn>`, multi-`<TxDtls>` with XSD-ordered `<Refs>` (`EndToEndId`, `UETR`, `TxId`) and optional transaction-level `<CdtDbtInd>`
  - `camt.054.001.08` (`BkToCstmrDbtCdtNtfctn`) — distinct `Camt054` type, parser, and serializer preserving `camt.054` namespace & XSD order
  - `pain.001.001.09` (`CstmrCdtTrfInitn`) — multi-`PmtInf`, preserved `PmtMtd` (`TRF`/`CHK`/`TRA`), computed/verified `GrpHdr/NbOfTxs` and optional `CtrlSum`

## Install

```sh
blood pkg add github:blood-finance/blood-iso20022@v0.1.0 --name blood_iso20022
```

## Verification & Benchmarks

Measured on Apple Silicon (`macos-arm64`, Blood `0.0.26`, `-O3`):

```sh
blood check
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --ubsan
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
```

- **Sanitizers & Fuzzing:** Clean under `--guard=underflow`, `--ubsan`, `--asan`, real ISO 20022 XSD verification across all 5 message types, and `--fuzz 5s` (**11,337 cases**, 673 edges, 0 failures).
- **Mutation Testing:** Verified with [`jackrdye/blood-mutants`](https://github.com/jackrdye/blood-mutants) at **86.56% raw kill rate (573/662 viable mutants; 94.87% on `types.blood`, 92.73% on `messages.blood`, ~98% non-equivalent, 0 unviable)** across 15 focused tests.

| Benchmark | Median | p95 | Peak RSS | Notes |
| :--- | ---: | ---: | ---: | :--- |
| `blood_iso20022.bench_parse_pacs008` | **5,333 ns/iter** | 5,793 ns/iter | 1.9 MiB | Full namespace-aware `pacs.008.001.08` XML parse + strict validation (~187k msgs/sec) |
| `blood_iso20022.bench_roundtrip_pacs008` | **10,550 ns/iter** | 10,638 ns/iter | 1.9 MiB | Full parse + XSD-ordered serialize + re-parse roundtrip (~95k roundtrips/sec) |

## Contributing & Security

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
