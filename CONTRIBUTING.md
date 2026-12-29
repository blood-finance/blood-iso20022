# Contributing to `blood-iso20022`

`blood-iso20022` is a pure, integer-exact, zero-capability (`caps: []`) ISO 20022 XML subset codec.

## Non-Negotiable Invariants

- **`caps: []` stays empty:** Never add `.Net`, `.Fs`, `.Clock`, or `.Process` capabilities.
- **Hard XXE & resource-budget enforcement:** Preserve strict rejection of `<!DOCTYPE`/`<!ENTITY` and explicit byte (`1 MiB`), depth (`32`), node (`16,384`), attribute (`32`), and QName (`256`) bounds.
- **XSD-ordered serialization & fail-closed parsing:** Any schema extension must preserve XSD element ordering (`lxml.etree.XMLSchema` verified) and reject unmodelled/out-of-order children rather than silently dropping fields.
- **Zero floats:** `Money` remains private-field, integer minor units with ISO 4217 currency validation.

## Local Verification

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --ubsan
blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 85
```

Contributions are dual-licensed under **`MIT OR Apache-2.0`**.
