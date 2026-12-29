# `blood-iso20022`

> **Experimental / Pre-Alpha — Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Not audited and not intended for production real-money settlement yet.

**`blood-iso20022`** is a hardened, integer-exact, zero-capability (`caps: []`) ISO 20022 bank payment rail XML codec written in [Blood](https://github.com/anomalyco/blood) — covering Australia's NPP, US FedNow, Europe's SEPA Instant, and SWIFT rails.

## Features (`v0.1.0`)

- **Zero ambient capabilities (`caps: []`):** Pure wire codec with zero `.Net`, `.Fs`, `.Clock`, or `.Process` authority.
- **Zero floats anywhere (`Money`):** Parses monetary text directly into exact `u64` minor units validated against ISO 4217 currency scales (`0` decimals for `JPY`/`KRW`/`VND`, `2` for `AUD`/`USD`/`EUR`/`GBP`, `3` for `BHD`/`KWD`/`OMR`, rejecting excess decimals like `12.345 AUD` or `10.5 JPY`).
- **Hardened against hostile XML:**
  - Hard-rejects `<!DOCTYPE`, `<!ENTITY`, `<!ELEMENT`, `<!ATTLIST` (`Error.XxeRejected` / `Error.EntityExpansionRejected`)
  - Rejects unknown `&entity;` expansion bombs
  - Enforces `MAX_XML_DEPTH = 32` to prevent nesting DoS
  - Escapes all serialized text (`&`, `<`, `>`, `"`, `'`) to prevent XML injection
- **Built-in banking identifier validators:** ISO 13616 IBAN (mod-97 checksum), ISO 9362 BIC8/BIC11, RFC 4122 UUIDv4 UETR, and Australian BSB (`NNN-NNN` / `NNNNNN`).
- **Four core ISO 20022 messages (parse + validate + serialize):**
  - `pacs.008` — FI-to-FI Customer Credit Transfer (`FIToFICstmrCdtTrf`)
  - `pacs.002` — Payment Status Report (`ACSC` / `ACCP` / `PDNG` / `RJCT` + ISO reason codes)
  - `camt.053` / `camt.054` — Bank-to-Customer Statement & Debit/Credit Notification
  - `pain.001` — Customer Credit Transfer Initiation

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
blood bench --samples 15 --min-ms 150
```

| Benchmark | Median | p95 | Peak RSS | Notes |
| :--- | ---: | ---: | ---: | :--- |
| `blood_iso20022.bench_parse_pacs008` | **3,827 ns/iter** | 3,881 ns/iter | 1.8 MiB | Full `pacs.008` XML parse + XXE check + BIC/UETR/Money validation (~261k msgs/sec) |
| `blood_iso20022.bench_roundtrip_pacs008` | **4,511 ns/iter** | 4,574 ns/iter | 1.8 MiB | Full parse + serialize roundtrip (~221k roundtrips/sec) |

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
