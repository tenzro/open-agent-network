# OAN gap analysis — 2026-05 synthesis

**Status.** **Non-normative working document.** This is a strategy and gap-analysis note, not a specification. It surveys where OAN (TNIP-001..022) stands against competing standards and identifies must-add items for the next revision. The normative protocol is in `spec/01-resolver.md` through `spec/22-x402-binding.md`; nothing in this document creates protocol obligations. Editorial scope: six topical areas — naming/identity, discovery/verification, skills/hosting/memory, payments/multi-chain/economics, federation/privacy/safety, compute/frameworks/standards. Drives the v1.0 roadmap.

**Caveat.** Claims dated 2025-2026 (LF AAIF formation, ERC-8004 mainnet, Walrus mainnet, MCP/A2A donations) need URL-level verification before publishing in any IETF Internet-Draft. Marked `[VERIFY]` where applicable.

## What OAN already covers well

- **Wire-level neutrality discipline.** No `tenzro` in gossip topics, well-known URIs, DID methods, schemas. Largest credibility asset versus Microsoft Open Agentic Web, Google A2A, and Cisco AGNTCY.
- **Identity (TNIP-001).** AgentCard composes with `did:web`, `did:key`, blockchain DIDs, ERC-8004. A2A content-type negotiation gives a real migration path.
- **Validation taxonomy (TNIP-005).** Four-mode (TEE / ZK / optimistic / restaked) covers the deployed verification zoo. Mandatory settlement leg gives the audit trail economic teeth.
- **Storage (TNIP-003).** MeshReceipt is the right veneer over Walrus / Filecoin PDP / Arweave / Codex / IPFS.
- **Federation (TNIP-006).** Sign-once-by-author, normative revocation, replay/loop defense. Stronger than ActivityPub on each.
- **Payments stance.** AP2 / x402 / MPP / ACP normatively named without inventing a fifth.

## Must-add gaps (block v1.0)

| # | Gap | Spec home |
|---|---|---|
| M1 | **Compute / inference-provider primitive (TNIP-008).** `ProviderCard` at `/.well-known/tn/provider-card.json` with models, capacity, pricing, latency SLAs, regions, attestation modes. Discover gets a `compute` filter block. ValidationRecord gets `work_kind=inference` evidence fields. | New TNIP-008 + amendments to TNIP-004, TNIP-005 |
| M2 | **Handles primitive (TNIP-007).** DNS / on-chain / federation roots. `also_known_as` and `migrated_from/to` on AgentCard (account migration per ATProto). | New TNIP-007 + amendment to TNIP-001 |
| M3 | **Subject-redaction verb.** Distinguish *publisher revocation* (TNIP-001 §4.5) from *subject redaction* (data-subject-initiated, propagates against publisher's wishes). Mesh tombstoning + Federation `op=remove` cascade. | Amendments to TNIP-003, TNIP-006 |
| M4 | **Selective-disclosure AgentCards** via SD-JWT / BBS+ derived proof. Same `verification_methods` verifies a redacted view. | Amendment to TNIP-001 + new TNIP-010 |
| M5 | **Query privacy on Discover (Tier 1 = OHTTP, RFC 9458).** `IndexCard.supports_oblivious_query: true`. PIR (Tier 2) deferred. | Amendment to TNIP-004 |
| M6 | **Audit-log endpoint on AgentCard.** Optional `audit_log: { endpoint, format, retention }` pointing at a Sigstore Rekor / CT-style transparency log. | Amendment to TNIP-001 |
| M7 | **C2PA Content Credentials binding** on ValidationRecord (`c2pa_manifest_uri`). RECOMMENDED for inference + skill-execution work. | Amendment to TNIP-005 |
| M8 | **Sandbox / runtime declaration** on Skills: `sandbox: { isolation: process\|vm\|tee, egress: none\|allowlist\|any, filesystem: ro\|rw-tmp\|persistent }`. | Amendment to TNIP-002 |
| M9 | **Memory primitive (TNIP-009).** Episodic / semantic / procedural / scratchpad memory; vector index pointers; fine-tune adapter slots; eval references. | New TNIP-009 |
| M10 | **Mirror-policy schema (Fediblock-equivalent).** Signed `(target_did, scope, reason_code, expires_at)` tuples as a federable entry kind. | Amendment to TNIP-006 |
| M11 | **Payments hardening.** CAIP-2/-10/-19/-25/-27/-122 normatively cited; refund / dispute primitives; RFC 9421 (HTTP Message Signatures); ERC-3009/2612/7702/4337/7715/7821 in informative refs. Payment-router IPN, escrow IPN, oracle IPN as future work. | Amendments to TNIP-001 §payments + integrations/payments.md |
| M12 | **First Internet-Draft submission.** `draft-tenzro-network-resolver-00` to IETF Independent Submissions before LF AAIF or competitors standardize their AgentCard variant. | Process |

## Strategic gaps (differentiator, post-v1.0)

- **zkTLS-attested off-chain capabilities** in AgentCard (`attested_capabilities: []` array with TLSNotary / Reclaim / zkPass proofs). Killer feature for agents acting against legacy web2 services. Tenzro's TEE infra is the natural producer.
- **Eval-record entry kind** (METR / Apollo / HarmBench-shaped) federable via TNIP-006 — federated leaderboard without anyone running one.
- **AI-BOM (CycloneDX 1.6 ML-BOM / SPDX 3.0 AI profile)** referenced from AgentCard. EU AI Act Art.53 transparency.
- **Output watermarking declaration** (`output_watermarking: { schemes: [synthid, c2pa, openai-watermark] }`).
- **Multi-sig / threshold AgentCards** (`verification_methods` with `{ type: "Threshold", threshold: 2, members: [...] }`). For DAOs, joint-control corporate agents, EU AI Act human-oversight requirements.
- **Federation graph reputation** (`RegistryAttestation` entry kind) — clients build reputation without OAN operating one.
- **MLS-encrypted A2A sessions** (RFC 9420) for legal / medical / M&A workflows. Future IPN.
- **KV-cache-as-resource** wire format (Mooncake / LMCache / NVIDIA Dynamo). Industry-first protocol primitive; too niche for v0.1.
- **Edge-inference declaration** (`inference_locality: [edge, private-cloud, public-cloud]`). Composes with TEE-attested validation.
- **Canonical pricing schema** (input / output token, image, audio-second, GPU-hour, latency-SLA-tier, cache-hit, batch). Referenced from AgentCard, IndexCard, ProviderCard, ValidationRecord.
- **Capability-negotiation primitive** composing MCP capabilities with Skills + validation requirements.
- **Reranker registry + embedding-model declaration** for Discover (so federated indexes can compose).
- **Proof-of-personhood slot** in AgentCard (Worldcoin / Idena / BrightID-shaped attestations).
- **DNS SVCB bootstrap** record for OAN resolution.

## Where Tenzro plugs in (implementation-level, not spec)

Tenzro is the obvious first reference impl for the differentiators because it has the substrate; the spec stays neutral.

- **ProviderCard issuer.** Tenzro's `ModelRegistry` becomes the first wire-visible TNIP-008 implementation.
- **zkTLS notary** running inside a Tenzro TEE (TDX / SEV-SNP).
- **Eval substrate.** Extending Tenzro's `ValidationRegistry` precompile to `EvalRecord` is ~200 lines.
- **OHTTP relay** alongside libp2p gossipsub gives "private Discover queries" as a Tenzro-only feature until others catch up.
- **C2PA manifests by default** at the federated-inference edge for image / video / audio outputs.
- **Subject-redaction propagation** via Mesh tombstone + Federation `op=remove` cascade — EU-grade GDPR compliance, hard sell for non-blockchain webs.
- **Multi-chain payment-protocol breadth** as the first runtime supporting all of AP2 / x402 / MPP / ACP / direct across the multi-chain footprint.

## Non-goals (declare explicitly)

- **Inbox / outbox push delivery** (ActivityPub-style). OAN federates registry entries, not messages — that's MCP / A2A's job.
- **Picking among the four validation modes.** RECOMMENDED guidance per work-kind is fine; mandating one is wrong.
- **Operating canonical Discover index, registry, validator.**
- **Agent runtime / model formats / prompt languages / workflow orchestration.** End-to-end principle.
- **Token, treasury, governance token.** Hard rule.
- **KYC / age-gating / jurisdiction enforcement at the protocol layer.** Policy at impl; provide vocabulary in non-normative annex.
- **Mixnets in the spec.** Transport profile, not wire spec.
- **Differential privacy mechanics for agent training.** Pre-AgentCard.

## Standards-track venue mapping

- TNIP-001 → IETF Independent Submission, then HTTPAPI WG. W3C DID Method Registry for `did:tn:` in parallel.
- TNIP-002 → LF AAIF working group (alongside MCP/A2A donations) or OASIS.
- TNIP-003 → IETF SECDISPATCH; coordinate IPFS / Filecoin / Walrus.
- TNIP-004 → LF AAIF (operational).
- TNIP-005 → Companion EIP to ERC-8004 + IETF COSE WG for cryptographic envelope.
- TNIP-006 → IETF HTTPAPI or MIMI WG.
- TNIP-007 Handles → IETF DNSOP (sits above the three competing agent-DNS drafts: ANS, DNS-AID, AgentDNS) `[VERIFY]`.
- TNIP-008 Compute → LF AAIF + liaison to MLCommons.
- TNIP-009 Memory → LF AAIF.
- TNIP-010 Credentials → W3C VC WG.
- TNIP-011 Auth → IETF OAuth / GNAP WGs.

## Numbering decision

- TNIP-007 — Handles
- TNIP-008 — Compute
- TNIP-009 — Memory
- TNIP-010 — Credentials profile (W3C VC 2.0)
- TNIP-011 — Auth (UCAN / ZCAP delegation)

## Sequencing

1. Wire schemas remaining (IndexCard, DiscoverQuery/Response, ValidationRecord, RegistryManifest, FeedEntry, ValidationRegistry.sol).
2. Surgical M3-M8, M10, M11 amendments to TNIP-001..006.
3. New TNIP-007 Handles spec.
4. New TNIP-008 Compute spec.
5. New TNIP-009 Memory, TNIP-010 Credentials, TNIP-011 Auth drafts.
6. Reference implementations (resolver-cli, skills-validator, mesh-prover).
7. Update overview / README / paper / IETF I-Ds.
8. Implementation registry entries for the substrate operators (one `implementations/<impl>.md` per implementation).
9. File `draft-tenzro-network-resolver-00` as IETF Independent Submission.

## Source agents

- `naming-identity` (a07d88f3170658f3a) — handles, DID adapters, account migration, proof-of-personhood
- `discovery-verification` (a81f349f4371ab1a1) — agents.txt, reranker registry, zkTLS, C2PA
- `skills-hosting-memory` (afab7fe5b241acbd4) — memory primitive, sandbox, runtime requirements
- `payments-multichain-economics` (a31833fba87724b01) — CAIP, RFC 9421, ERC catalogue, payment router, escrow
- `federation-privacy-safety` (a37ed2d82f2318b03) — selective disclosure, OHTTP, audit log, redaction, AI-BOM
- `compute-frameworks-standards` (adb65d27d1fa8ed67) — ProviderCard, IETF venue mapping
