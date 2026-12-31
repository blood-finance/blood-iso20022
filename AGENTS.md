# `blood-iso20022` — Agent & Contributor Guide

Integer-exact ISO 20022 XML parser/serializer (`pacs.008`, `pacs.002`, `camt.053`, `camt.054`, `pain.001`) with hard XXE rejection (`caps: []`). (Verified on Blood `0.0.28`.)

## 1. Fast Orientation
```sh
blood map .                  # Package modules & public symbols
blood show blood_iso20022.Error  # Inspect typed error / core definitions
```

## 2. File Map
- `xml.blood` — Bounded XML subset parser/writer rejecting DOCTYPE, ENTITY/XXE, and excessive depth
- `ids.blood` — IBAN (mod-97), BIC, LEI, UETR (UUIDv4), and ISO 8601 validators
- `types.blood / messages.blood` — Typed ISO 20022 payment/statement structs and canonical codecs
- `xml_tests.blood / messages_tests.blood / iso20022_tests.blood / bench_tests.blood` — Tests & benchmarks

## 3. Hard Invariants
- Strict `caps: []` and zero floats (amounts stay exact integer minor units).
- Hard fail-closed rejection of `<!DOCTYPE`, `<!ENTITY`, malformed IBAN/BIC, and control characters.
- Keep `bench_*` functions strictly in `bench_tests.blood` and `blood lint` at `0` findings.

## 4. Mandatory Verification Gate
```sh
blood check --all-errors && blood lint
blood test && blood test --release --engine native
blood test --release --guard=underflow && blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 90
```
