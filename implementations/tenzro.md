# Tenzro Network as an OAN Reference Implementation

**Status:** Informational.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.

## 1. Purpose

This document maps Tenzro Network — the full-stack reference implementation — onto each of the six OAN specifications. It is informational, not normative. The OAN specs are the authority. Tenzro is one conformant implementation; others are encouraged.

The mapping is presented per spec. Each section names the Tenzro subsystem that satisfies the spec, the wire types it produces, the on-chain or off-chain anchor, and any open conformance gaps.

## 2. The Tenzro stack

Tenzro Network is an integrated reference implementation covering identity, payments, hosting, discovery, validation, and federation. Components:

| Layer | Tenzro component | OAN spec satisfied |
|---|---|---|
| Identity (DIDs, AgentCards, credentials) | `tenzro-identity` (TDIP) | TNIP-001 |
| Skills (procedural memory packaging) | `tenzro-agent-kit`, OpenClaw skills | TNIP-002 |
| Hosting (content-addressed, attested storage) | `tenzro-storage` Mesh layer | TNIP-003 |
| Discovery (conversational, citation-grounded) | Tenzro Discover (planned, on `tenzro-model` registry) | TNIP-004 |
| Validation (TEE / ZK / optimistic / restaked) | `tenzro-tee`, `tenzro-zk`, `ZkCommitmentRegistry`, `ValidationRegistry` precompile | TNIP-005 |
| Federation | `tenzro-network` registry mirror (planned) | TNIP-006 |
| Settlement | `tenzro-settlement`, `tenzro-payments` (MPP / x402 / AP2 / ACP / native) | cross-cutting |
| Consensus / ledger | `tenzro-consensus` (HotStuff-2), `tenzro-vm` | cross-cutting |

OAN specs do not require a blockchain. Tenzro happens to ship one because the reference implementation also serves as a settlement and validation registry for the agent economy. An OAN-conformant implementation may operate without any chain.

## 3. TNIP-001 (Resolver) on Tenzro

### 3.1 DID method

Tenzro registers `did:tenzro:` (W3C method registration in flight). Tenzro DIDs interoperate with OAN DIDs as follows:

- A Tenzro identity `did:tenzro:human:<uuid>` or `did:tenzro:machine:<controller>:<uuid>` MAY be referenced by OAN agents directly.
- A Tenzro agent card published at `https://<host>/.well-known/tn/agent-card.json` is an OAN AgentCard; Tenzro additionally publishes `did:tenzro:` resolution metadata on the Tenzro Ledger.
- For OAN interoperability Tenzro recommends the AgentCard's `id` field carry both the `did:tenzro:` and an equivalent `did:tn:` (or `did:web:`) form for clients that resolve only OAN DID methods.

### 3.2 AgentCard production

`tenzro-identity::TenzroIdentity` projects to the OAN AgentCard via the following mapping:

| OAN field | Tenzro source |
|---|---|
| `id` | `TenzroIdentity::did` (and aliases) |
| `version` | `TenzroIdentity::version` (incremented per identity update) |
| `verification_methods` | `TenzroIdentity::verification_methods` (Ed25519 + Secp256k1 public keys) |
| `authentication`, `assertion_method`, `key_agreement` | TDIP authentication scope mapped directly |
| `transports` | Static: MCP at `mcp.<host>`, A2A at `a2a.<host>`; per-agent overrides via TDIP service entries |
| `payments` | `IdentityPaymentBinder` payment bindings (MPP / x402 / AP2 / ACP / native) |
| `skills` | Skills registered for this DID via `tenzro-agent-kit` |
| `mesh_pointers` | `tenzro-storage` blob references owned by this DID |
| `validation_refs` | Recent ValidationRecords from `ValidationRegistry` precompile filtered by `agent_did` |
| `signature` | JCS-canonicalized JSON, signed with the agent's authentication key |

### 3.3 Authoritative resolution

For `did:tenzro:` the authoritative source is the Tenzro Ledger's `tenzro-identity` registry, queried via the `tenzro_resolveIdentity` and `tenzro_resolveDidDocument` JSON-RPC methods.

For `did:web:`, `did:key:`, and other DID methods carried in an OAN AgentCard, Tenzro defers to the underlying method's resolver per TNIP-001 §4.4.

### 3.4 Conformance gaps

- AgentCard publication at `/.well-known/tn/agent-card.json` is not yet wired into the desktop app. Currently AgentCards are exposed via JSON-RPC; an HTTP wrapper publishing the well-known location is a small follow-up.

## 4. TNIP-002 (Skills) on Tenzro

### 4.1 Skill format

Tenzro `tenzro-agent-kit` reference templates (`crates/tenzro-agent-kit/reference_templates/*.json`) currently use a JSON manifest format. Migration to the OAN SKILL.toml format is mechanical:

- The `name`, `version`, `description`, `license`, `author` fields map directly.
- The runtime block (`transports`, `payments`, `modalities`) maps directly.
- The Tenzro `creator_wallet` and `5%_commission` fields move to an `extensions.tenzro.marketplace` namespace per TNIP-002 §4.8 (vendor extensions).

### 4.2 Skill identity

Tenzro skills addressable as `<author.did>/<skill.name>@<version>` per TNIP-002 §4.4. Content-addressed lookup via `skill.body.hash` resolves through the Mesh layer per TNIP-003.

### 4.3 Loading and execution

`tenzro-agent::AgentRuntime::SpendingPolicy` and TDIP `DelegationScope` together provide the gating TNIP-002 §4.5 requires:

- `IdentityRegistry::enforce_operation()` checks the protocol-level scope (max_transaction_value, allowed_operations).
- `SpendingPolicyResolver` checks the runtime ceiling (max_per_transaction, max_daily_spend).
- A skill that requires capability X but the agent's TDIP delegation scope omits X MUST NOT execute. This matches TNIP-002's MUST.

### 4.4 Conformance gaps

- The TOML manifest format is not yet emitted by `tenzro-agent-kit`. JSON output is current; TOML is the OAN normative form. A `tenzro skill export --format=oan-toml` command is a small follow-up.
- The skill body archive format (tar, hashed uncompressed) is not yet enforced. Today Tenzro ships skills as JSON blobs with embedded fields; migration to `tar` archives matches TNIP-002 §4.6.

## 5. TNIP-003 (Mesh) on Tenzro

### 5.1 Mesh node implementation

`tenzro-storage` provides RocksDB-backed local storage on validator nodes, erasure-coded with Reed–Solomon `k=4, m=2`. Per TNIP-003 §4.9, this is one valid implementation; nothing in the spec privileges it.

### 5.2 MeshNodeCard

Tenzro validators publish a MeshNodeCard implicitly via the `tenzro_listProviders` and `tenzro_getProviderStats` RPCs. Explicit `MeshNodeCard` JSON publication at `https://<validator>/.well-known/tn/mesh-node-card.json` is the conformance gap.

### 5.3 AttestationRequest / MeshReceipt

Tenzro's settlement and storage flow already produces:

| OAN type | Tenzro source |
|---|---|
| `AttestationRequest` | `tenzro-settlement::ChannelOpen` for a content-addressed blob storage channel |
| `MeshReceipt` | `tenzro-storage::StorageReceipt` (signed by the validator) |
| Proof scheme `pdp-v1` | Tenzro PDP-v1 challenges run by validators |
| Proof scheme `por-redstuff-v1` | Not implemented (Walrus integration is the planned path) |

### 5.4 Replication factor

Tenzro replicates blobs across the validator set (currently 4 in testnet: 3 StatefulSet + 1 RPC pod). For mainnet, the `replication_factor=3` minimum will be enforced across independent operator domains.

### 5.5 Conformance gaps

- Explicit MeshNodeCard JSON publication.
- Walrus-backed proof scheme `por-redstuff-v1`.
- Cross-operator independence for mainnet `replication_factor` enforcement.

## 6. TNIP-004 (Discover) on Tenzro

### 6.1 Discover index

A Tenzro Discover index over the validator set is a planned subsystem. The substrate is in place:

- `tenzro-model::ModelRegistry` indexes models per-provider.
- `tenzro-agent-kit::AgentTemplateRegistry` indexes skill templates.
- `tenzro-identity::IdentityRegistry` indexes agent identities.

A unified Discover index card (per TNIP-004 §4.1) and a `query_endpoint` accepting natural-language queries with structured filters is the new component. The intended implementation:

- Embedding model: Qwen3-Embedding 4B with Matryoshka 768/512/256 truncation (Tenzro `TextEmbeddingRuntime` already supports this via `tenzro-model`).
- Vector backend: Turbopuffer or LanceDB.
- Hybrid retrieval (BM25 + dense) per TNIP-004 §7 recommendation.

### 6.2 Verifiability

The `verifiability=merkle` mode requires publishing a corpus root and serving Merkle inclusion proofs. Tenzro's `tenzro-storage` MPT (Merkle Patricia Trie) primitive provides the root computation; serving inclusion proofs at the `query_endpoint` is the conformance gap.

### 6.3 Conformance gaps

- Discover index implementation (substrate exists, UI/API does not).
- Corpus-root signing and Merkle proof serving.

## 7. TNIP-005 (Validation) on Tenzro

This is where Tenzro is most complete relative to the spec.

### 7.1 Validation modes

| OAN mode | Tenzro implementation |
|---|---|
| `tee-attested` | `tenzro-tee` with Intel TDX, AMD SEV-SNP, AWS Nitro, NVIDIA GPU CC. Real X.509 chain verification, real ECDSA verification of QE/COSE signatures. |
| `zk-proven` | `tenzro-zk` Plonky3 STARKs over KoalaBear field. Three AIRs: `inference`, `settlement`, `identity`. Generic verifier dispatch via `verify_proof_envelope`. |
| `optimistic` | Not yet implemented natively; receipts referencing Arbitrum BoLD are accepted via the bridge layer. |
| `restaked` | Not yet implemented natively; receipts referencing EigenLayer AVS are accepted via the bridge layer. |

### 7.2 ValidationRecord production

Tenzro produces ValidationRecords through:

- `ZK_VERIFY` precompile (0x1007) on the EVM consults `ZkCommitmentRegistry` for zk-proven records. Commitment hash exactly matches TNIP-005 §4.4: `SHA-256(circuit_id ‖ proof_bytes ‖ Σ(len_le(pi) ‖ pi))`.
- `TEE_VERIFY` precompile (0x1006) for tee-attested records.
- `ValidationRegistry` precompile (0x101c) for general records, byte-compatible with ERC-8004 selectors.

### 7.3 Settlement leg

Every Tenzro ValidationRecord carries a settlement leg referencing one of:

- AP2 cart-mandate hash (Tenzro AP2 validator wired to TDIP DelegationScope).
- x402 settlement transaction (via Coinbase CDP facilitator).
- MPP receipt + session ID.
- Direct on-chain TNZO transfer.

This satisfies TNIP-005 §4.7.

### 7.4 Storage of records

Tenzro stores ValidationRecords in three places concurrently, all permitted by TNIP-005 §4.8:

- On-chain `ValidationRegistry` precompile (RocksDB-backed).
- The `ZkCommitmentRegistry` for zk-proven records (O(1) on-chain lookup).
- Optionally federated via the planned TNIP-006 federation layer.

### 7.5 Conformance gaps

- Native `optimistic` mode (challenge windows, dispute resolution coordinator) is not implemented; records of this mode are accepted by the verifier when the evidence is verifiable, but Tenzro is not the arbitration chain.
- Native `restaked` mode (operator-set tracking, BLS aggregate verification on-chain) is not implemented for Tenzro itself acting as a restaked operator; Tenzro can verify EigenLayer-produced receipts via the bridge.

## 8. TNIP-006 (Federation) on Tenzro

### 8.1 Status

Federation is the least-built layer in Tenzro. The substrate is in place:

- `tenzro-network` gossipsub topics include `tenzro/agents`, `tenzro/models`, `tenzro/status`. These are Tenzro-native; an OAN federation feed `tn/federation/1.0.0` is a new topic.
- Each Tenzro validator already maintains a signed corpus over agents, models, and skills. Producing a `RegistryManifest` is mechanical.

### 8.2 Federation graph

The intended Tenzro federation graph:

- Tenzro validators publish a RegistryManifest describing the corpus (agents + skills + models + validation records).
- Tenzro federates to the MCP Registry (registry.modelcontextprotocol.io) by translating Tenzro's MCP server registrations into OAN FeedEntry envelopes.
- Tenzro federates to AGNTCY Agent Directory by translating TDIP identities into AGNTCY DIDs (subset).
- Tenzro federates to ENS by reading ENS subdomains for agents and treating them as entries to mirror.

### 8.3 Conformance gaps

- RegistryManifest publication.
- Feed endpoint (`json-seq` per RFC 7464).
- Pull/push subscriber loops.
- Bidirectional federation with MCP Registry, AGNTCY, ENS.

This is the largest single gap. It is also the smallest from a code perspective — TNIP-006 §7 estimates 1,500 lines for a reference participant.

## 9. Wire-format adoption

The OAN wire schemas live at `spec/wire/*.schema.json`. Tenzro's adoption strategy:

| Wire type | Adoption |
|---|---|
| `agent-card.schema.json` | TDIP identity → AgentCard projector. New, ~300 lines. |
| `skill-manifest.schema.json` | `tenzro-agent-kit` JSON → SKILL.toml exporter. New, ~400 lines. |
| `mesh-node-card.schema.json` | `tenzro-storage` provider → MeshNodeCard exporter. New, ~200 lines. |
| `attestation-request.schema.json` | Already structurally compatible with `tenzro-settlement::ChannelOpen`. Renaming + alignment. |
| `mesh-receipt.schema.json` | Already structurally compatible with `tenzro-storage::StorageReceipt`. Renaming + alignment. |
| `index-card.schema.json` | New, with Discover index implementation. |
| `discover-query.schema.json` / `discover-response.schema.json` | New. |
| `validation-record.schema.json` | Existing on-chain record → JSON envelope. ~250 lines including evidence dispatch. |
| `registry-manifest.schema.json` / `feed-entry.schema.json` | New. |

Total Tenzro adoption work for OAN conformance: estimated 3,000–4,000 lines across exporters and one new federation participant. This is small relative to Tenzro's overall codebase.

## 10. Coordination between repos

The OAN repository (`tenzro/open-agent-network`) is the spec authority. The Tenzro repository (`tenzro/tenzro-network`) is one implementation.

- The OAN repo MUST NOT reach into Tenzro source. OAN specs are independent.
- The Tenzro repo MAY ship a `docs/oan-conformance.md` pointer back to the OAN specs. This is informational, not normative for OAN.
- This file (`implementations/tenzro.md`) is the only place OAN documents Tenzro specifics. Updates to Tenzro that change the mapping update this file.

## 11. Other implementations

Implementers building OAN participants from non-Tenzro stacks are encouraged to add `implementations/<their-stack>.md` per the same template. Anticipated entries:

- `implementations/mcp-registry.md` — translating MCP Registry's existing API into OAN Federation feeds.
- `implementations/agntcy-directory.md` — same for AGNTCY Agent Directory.
- `implementations/ens-agents.md` — ENS subdomains as a (read-only) federated registry.
- `implementations/erc-8004-mirror.md` — Ethereum mainnet ERC-8004 contracts as a Validation Registry mirror.

OAN does not pick a winner among these. The wire format is the contract.

## 12. References

- OAN Overview (`spec/00-overview.md`).
- TNIP-001 OAN Resolver (`spec/01-resolver.md`).
- TNIP-002 OAN Skills (`spec/02-skills.md`).
- TNIP-003 OAN Mesh (`spec/03-mesh.md`).
- TNIP-004 OAN Discover (`spec/04-discover.md`).
- TNIP-005 OAN Validation (`spec/05-validation.md`).
- TNIP-006 OAN Federation (`spec/06-federation.md`).
- Tenzro Network repo: <https://github.com/tenzro/tenzro-network>.
