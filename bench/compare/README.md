# `blood-iso20022` — Cross-Language Comparison Harness

Reproducible apples-to-apples benchmarks comparing pre-alpha **Blood `0.0.26` (`-O3`)** against a zero-dependency **Rust `1.100.1` (`-C opt-level=3`)** parser and **Python `3.9.6` (`xml.etree.ElementTree`, C-backed `expat`)** on the exact same 1,039-byte `pacs.008.001.08` XML message.

## How to Reproduce

```sh
./bench/compare/run.sh
```

## Measured Results (Apple M4 Max, macOS 27.3)

| Workload | Blood `0.0.26` (`-O3`) | Rust `1.100.1` (`-O3`, minimal XML) | Python `3.9.6` (`expat` C stdlib) | Honest Takeaway |
| :--- | ---: | ---: | ---: | :--- |
| **Parse `pacs.008.001.08` XML** *(XXE check + parse + extract exact minor-unit amount `125075`)* | **7.49 µs** (~133k/s) | **2.84 µs** (~352k/s) | 19.91 µs (~50k/s) | Minimal Rust is **2.63x faster**; Blood performs substantially more validation per message and is still **2.66x faster than Python's C-backed `expat`**. |

## Fairness & Caveats

- **Scope difference (important):** `blood_iso20022.parse_pacs008` runs the full production pipeline — XML 1.0 `Char` legality checks, namespace resolution, depth/node/attr/name budgets, strict schema-ordered child validation, ISO 4217 currency validation, BIC/UETR/ISO 8601 date/datetime checks, and `NbOfTxs` verification. The Rust and Python baselines intentionally keep minimal zero-dependency code that rejects `<!DOCTYPE`/`<!ENTITY`, parses the DOM, and extracts the core fields + integer minor-unit amount.
- A production Rust parser doing full XSD-ordered field validation would sit closer to Blood, though mature LLVM Rust still leads pre-alpha Blood on allocation-heavy DOM building.
