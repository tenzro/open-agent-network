# OAN reference implementations

Small, neutral reference implementations of OAN protocol primitives. None of these is a canonical or production implementation — each is the smallest thing that demonstrates the wire-level shape of a spec.

| Crate | Spec | What it does |
|---|---|---|
| [`resolver-cli`](resolver-cli/) | [TNIP-001](../spec/01-resolver.md) | Resolves a DID (`did:web`, `did:tf`, `did:key`) to an AgentCard and verifies its signature. |
| [`skills-validator`](skills-validator/) | [TNIP-002](../spec/02-skills.md) | Validates an OAN Skill manifest against the JSON Schema, checks the deterministic archive hash, and verifies the publisher signature. |
| [`mesh-prover`](mesh-prover/) | [TNIP-003](../spec/03-mesh.md) §4.5 | Demonstrates the `pdp-v1` proof-of-data-possession challenge/response loop over a Merkle tree. |

All three are Apache-2.0 and `publish = false` — they are not published to crates.io. They exist to be readable, not to be depended on.

## Build all

```
cd reference
cargo build --release --workspace
```

(There is no top-level `Cargo.toml` workspace yet; each crate is built individually until a workspace is set up.)

## Why these three first

These are the three primitives a fresh implementer most often needs to verify:

1. *Did I produce a resolvable AgentCard?* → `resolver-cli`
2. *Did I produce a valid Skill manifest?* → `skills-validator`
3. *Can my Mesh node respond to a PDP challenge?* → `mesh-prover`

Reference implementations for TNIP-004 (Discover), TNIP-005 (Validation), TNIP-006 (Federation), and TNIP-007..011 (composition layer) will follow as those specs stabilize.
