# oan-skills-validator

Reference validator for OAN Skill manifests, conforming to **TNIP-002 OAN Skills v0.1**.

This is a small, neutral reference implementation. It is not the canonical implementation; any implementation that produces equivalent verdicts against the conformance suite is equally valid.

## What it validates

Given a path to a skill directory containing `SKILL.toml`, `README.md`, and the rest of the skill body, the validator:

1. Parses `SKILL.toml`.
2. Validates it against `spec/wire/skill-manifest.schema.json` (translated to JSON via the TOML parser).
3. Verifies `skill.body.hash` matches the computed hash of the canonical tar archive of the skill body (excluding `SKILL.toml` itself, per TNIP-002 §4.6).
4. Verifies `skill.signature.proofValue` against the author DID's verification key. (For the bundled tests, the validator accepts a signature key supplied via `--pubkey`; production resolution per TNIP-001 is out of scope for this CLI.)
5. Verifies `skill.license` is a known SPDX identifier (heuristic check; full SPDX validation may be enabled with `--spdx-strict`).
6. Verifies `skill.runtime.transports`, `skill.runtime.payments`, and `skill.runtime.modalities` are non-empty and use known values.
7. If `[skill.sandbox]` is present (TNIP-002 §4.4a), verifies fields against allowed values.
8. If `[skill.runtime_requirements]` is present (TNIP-002 §4.4b), verifies fields.

## Usage

```
oan-skills-validator <path-to-skill-dir> [--pubkey <multibase>] [--schema <path>] [--spdx-strict]
```

Exit codes:
- `0`: valid.
- `1`: structural / parse failure.
- `2`: schema validation failure.
- `3`: hash mismatch.
- `4`: signature verification failure.
- `5`: license / runtime validation failure.

## Build

```
cargo build --release
```

## License

Apache-2.0.
