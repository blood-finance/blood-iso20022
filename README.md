<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img src="assets/banner-dark.svg" alt="blood-iso20022 — Integer-exact ISO 20022 XML codec (pacs.008/002, camt.053/054, pain.001)" width="100%" />
  </picture>
</div>

<p align="center">
  <strong>Integer-exact ISO 20022 XML codec (pacs.008/002, camt.053/054, pain.001).</strong>
</p>

<p align="center">
  <a href="https://github.com/anomalyco/blood"><img src="https://img.shields.io/badge/Blood-0.0.28-dc2626?style=flat-square" alt="Blood 0.0.28" /></a>
  <img src="https://img.shields.io/badge/caps-none%20%5B%5D-dc2626?style=flat-square" alt="caps: []" />
  <a href="https://github.com/jackrdye/blood-mutants"><img src="https://img.shields.io/badge/mutants-87.65%25-238636?style=flat-square" alt="Mutation kill rate 87.65%" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1f6feb?style=flat-square" alt="MIT OR Apache-2.0" /></a>
</p>

<p align="center">
  <a href="#verification--performance-scorecard">Scorecard</a> ·
  <a href="#install">Quickstart</a> ·
  <a href="https://github.com/blood-finance">Blood Finance Org</a>
</p>

> [!WARNING]
> **Pre-alpha / unaudited.** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Not audited and not intended for production real-money funds — use synthetic data only.

## Verification & Performance Scorecard

| Axis | Verified Status (`Blood 0.0.28 #43475fb3` check/lint/test/fuzz; baseline mutants/benches `0.0.26`, Apple M4 Max) |
| :--- | :--- |
| **Capability Isolation** | `caps: []` · zero production `needs {}` host services |
| **Checks & Sanitizers** | `blood check --all-errors` · `0` lint · 15/15 VM & `-O3` · `--guard=underflow` · `--asan` *(note: `--ubsan` also passes, instruments C/ObjC only)* |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (6,348–11,337 cases / 673–674 edges observed across runs) |
| **Mutation Testing** | [`blood-mutants`](https://github.com/jackrdye/blood-mutants) unfiltered: **70.01%** (1,074/1,534, **0 unviable**; **87.65%** on `xml+messages+types`, **57.06%** on static `ids.blood` tables) |
| **Schema Validation** | **5/5** sampled message outputs validated offline against external ISO 20022 XSDs (`lxml.etree.XMLSchema`) |
| **Native `-O3` Speed** | `parse_pacs008`: **7.49 µs** (vs. minimal Rust `-O3` 2.84 µs, Python C `expat` 19.91 µs — **2.66x faster than Python**) — see [bench/compare](bench/compare/README.md) |

## Supported Schemas, Guarantees & Subset Boundaries (`v0.1.0`)

- **Zero host capabilities (`caps: []`):** Pure wire codec declaring `caps: []` and zero production `needs { ... }` host services.
- **Invariant-preserving `Money` (zero floats):** Private fields constructed only through `Money.parse` or `Money.from_minor_units`, enforcing ISO 4217 decimal scales (`0`, `2`, `3`, `4` across a versioned 71-currency static allowlist, including historical `BGN`) and a conservative fixed-point minor-unit ceiling (`MAX_ISO_MINOR_UNITS = 999_999_999_999_999_999`, i.e., `10^18 - 1` minor units — slightly stricter than XSD `totalDigits = 18` for trailing zeros). Distinguishes `Error.InvalidCurrency` from `Error.UnsupportedCurrency`.
- **Hardened namespace-aware XML 1.0 parser:**
  - Hard-rejects `<!DOCTYPE`, `<!ENTITY`, `<!ELEMENT`, `<!ATTLIST` and custom `&entity;` expansion bombs
  - Enforces byte (`1 MiB`), nesting depth (`32`), node count (`16,384`), total lexical attribute/xmlns count (`32/elem`), and QName length (`256`) limits
  - Resolves XML namespaces properly: `xmlns`/`xmlns:*` declarations and foreign-prefixed attributes (`f:Ccy`) can never shadow unqualified attributes (`Ccy`); duplicate attributes and duplicate singletons are rejected
  - Validates every modelled element-only ISO container strictly against its schema child sequence (rejecting unmodelled child elements, out-of-order elements, conflicting XSD choices, and non-whitespace character data)
  - Rejects mixed child elements inside leaf fields, preserves whitespace around comments, validates XML 1.0 `Char` legality on input and output, and decodes UTF-8 numeric character references (`&#...;` / `&#x...;`) up to `U+10FFFF`
- **Banking identifier & ISO 8601 validators:**
  - **ISO 13616 IBAN:** Versioned 77-country static subset length table (not the full IBAN registry), canonical check digits (`02..=98`), national BBAN character-class checks for major jurisdictions, and streaming mod-97 checksum; preserved via `AccountId { Iban | Other }`
  - **ISO 9362 BIC8/BIC11 (`BICFIDec2014Identifier`):** 4-character alphanumeric prefix + all 249 ISO 3166-1 alpha-2 country codes plus `XK` (Kosovo) + location/branch; supported alongside `<ClrSysMmbId><MmbId>` via `AgentId { Bic | ClrSysMmbId }` (mutually exclusive in this subset)
  - **RFC 4122 lowercase hex UUIDv4 UETR**, **ISO 8601 dates** (years `1900–9999`) & **W3C XSD datetimes** (timezone offsets bounded to `[-14:00, +14:00]`, up to 9 fractional digits), and **syntax-only Australian BSB** (`validate_bsb` accepts `NNNNNN` or `NNN-NNN`)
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

Or pin directly in `package.blood` with zero ambient capabilities:

```blood
deps: [
    Dep {
        name: "blood_iso20022"
        source: .Git {
            url: "https://github.com/blood-finance/blood-iso20022"
            tag: "v0.1.0"
        }
        caps: []
    }
]
```

```sh
blood pkg lock && blood map blood_iso20022
```

> Star `blood-iso20022` to keep XSD-ordered `pacs.008`/`camt.053`/`pain.001` parsing and zero-float IBAN/BIC validation on hand.

## Verification & Benchmarks

Sampled serialized outputs for all five message types were independently validated offline against external ISO 20022 XSD schemas via `lxml.etree.XMLSchema` (XSD files are not bundled in this repository). Verified on Apple Silicon (`macos-arm64`, Blood `0.0.26` `#26b18274`; benchmark timings vary with CPU model and machine load):

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
```

- **Sanitizers & Fuzzing:** Clean across 15 tests under `--guard=underflow`, `--asan`, and timed VM `--fuzz 5s` (0 failures).
- **Mutation Testing:** Verified unfiltered with [`jackrdye/blood-mutants`](https://github.com/jackrdye/blood-mutants) (`blood-mutants --repo . --workers 8`) at **70.01% raw unfiltered kill rate (1,074/1,534 viable mutants, 0 unviable, 2 timeouts)** — **87.65%** (573/656) across the XML parser, types, and 5 message schemas (`types.blood` **93.85%** 183/195, `messages.blood` **91.43%** 96/105, `xml.blood` **82.58%** 294/356) and **57.06%** (501/878) across the static country/IBAN lookup tables in `ids.blood`.

| Benchmark | Sampled Median (`-O3`, quiet M-series) | Peak RSS | Notes |
| :--- | ---: | ---: | :--- |
| `blood_iso20022.bench_parse_pacs008` | **5,333 ns/iter** | 1.9 MiB | Full namespace-aware `pacs.008.001.08` XML parse + strict validation (~187k msgs/sec) |
| `blood_iso20022.bench_roundtrip_pacs008` | **10,550 ns/iter** | 1.9 MiB | Full parse + XSD-ordered serialize + re-parse roundtrip (~95k roundtrips/sec) |

## Contributing & Security

See [AGENTS.md](AGENTS.md) (for coding agents & fast repo orientation), [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
