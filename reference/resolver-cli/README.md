# oan-resolver

Reference CLI for resolving DIDs to AgentCards, conforming to **TNIP-001 OAN Resolver v0.1**.

This is a small, neutral reference implementation. It is not the canonical implementation.

## What it does

Given a DID, the resolver:

1. Dispatches by DID method.
   - `did:web:` — fetches the AgentCard from the well-known URI per W3C DID Web.
   - `did:tn:` / `did:tn:` — fetches via `--registry <https://...>` argument (no canonical OAN registry exists; per TNIP-001 §4.5 multiple parallel registries are explicitly permitted).
   - `did:key:` — derives a stub AgentCard from the embedded public key (no remote fetch).
2. Validates the document against `spec/wire/agent-card.schema.json`.
3. Verifies the JCS-canonicalized signature against one of the `verification_methods`.
4. Honors `expires_at` (refusing past-expiry cards).
5. Honors `version` monotonicity if a previous version is provided via `--prev <version>`.

Authoritative-source behavior for production-grade resolution (federation, validation-record cross-checks, etc.) is out of scope for this CLI.

## Usage

```
oan-resolver <did> [--registry https://...] [--prev <version>] [--no-verify]
```

Output: the validated AgentCard JSON to stdout, or a structured error to stderr.

Exit codes:
- `0`: resolved + validated.
- `1`: DID syntax error.
- `2`: fetch failure.
- `3`: schema validation failure.
- `4`: signature verification failure.
- `5`: expired or rolled-back card.

## Build

```
cargo build --release
```

## License

Apache-2.0.
