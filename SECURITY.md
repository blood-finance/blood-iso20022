# Security Policy (`blood-iso20022`)

> **Pre-Alpha / Unaudited:** `blood-iso20022` is experimental and is not a certified rail conformance suite for NPP, FedNow, SEPA Instant, or SWIFT CBPR+.

## Security Scope

High-priority issues for `blood-iso20022` include:
- XXE, DTD, or entity-expansion acceptance or XML parser resource-budget bypasses (DoS / OOM / stack exhaustion)
- Namespace shadowing, duplicate attribute/element smuggling, or silent dropping of financial fields
- `Money` currency-scale confusion, decimal parsing truncation, or `CtrlSum` bypass
- IBAN / BIC / UETR / ISO 8601 validation bypasses or UTF-8 decoding flaws

## Private Disclosure

Do **not** file public issues for security bugs. Report privately via **GitHub Security Advisories** ("Security" → "Report a vulnerability") with a minimal XML/input reproducer.
