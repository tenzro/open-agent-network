# Tenzro Network as an OAN Reference Implementation

**Status:** Informational.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-12.

## 1. Purpose

This document maps Tenzro Network onto each of the six OAN specifications. It is informational, not normative. The OAN specs are the authority. Tenzro is one implementation; others are encouraged.

The mapping is presented per spec. Each section names the Tenzro subsystem that corresponds to the spec, the records it produces, where they are anchored, and the open conformance gaps. Where Tenzro has no counterpart for an OAN object, the section says so rather than describing planned work as present.

## 2. The Tenzro stack

Tenzro Network is a node and ledger covering identity, payments, storage, model serving, and verification. Components relevant to OAN:

| Layer | Tenzro component | OAN spec |
|---|---|---|
| Identity (DIDs, DID Documents, agent authority) | `tenzro-identity` (TDIP), agent Terms in `tenzro-vm` | TNIP-001 |
| Skills and applications | OpenClaw skills (`SKILL.md`); applications run in harnesses over the public RPC/MCP/A2A surface; generic registry entries in consensus state | TNIP-002 |
| Hosting (content-addressed, proven storage) | `tenzro-storage-provider` over the iroh data plane (`tenzro-iroh`) | TNIP-003 |
| Discovery | Model, provider and registry listings (`tenzro-model`, generic registry); no Discover index | TNIP-004 |
| Validation | `tenzro-tee`, `tenzro-zk`, the `TEE_VERIFY` and `ZK_VERIFY` precompiles, signed inference receipts and optimistic inference faults | TNIP-005 |
| Federation | None | TNIP-006 |
| Settlement and payments | `tenzro-settlement` (escrow and vouchers), `tenzro-payments` (x402, MPP, AP2, ACP, UCP) | cross-cutting |
| Consensus and execution | `tenzro-consensus` (TDC), `tenzro-vm` (EVM, SVM token view, native operations) | cross-cutting |

OAN specs do not require a blockchain. Tenzro ships one because it also serves as a settlement and verification layer. An OAN-conformant implementation may operate without any chain.

Consensus is TDC: a signature-free DAG for ordering, with checkpoint certificates signed by validators' hardware-held post-quantum keys (ML-DSA-65, with an SLH-DSA-SHAKE-192s key on registration and key changes). The node reports `ordered` and `certified` finality; bridges act on `certified`.

Gossip runs over iroh-gossip on the node's iroh endpoint. MCP is served over Streamable HTTP (and over the iroh ALPN `tenzro/mcp`); A2A 1.0 over HTTP JSON-RPC (and over the iroh ALPN `tenzro/a2a`).

Task markets, purchases with dispute panels, training jobs and other applications are not part of the protocol. They run in harnesses (`@tenzrolabs/harness`) over the public RPC/MCP/A2A/SDK surface with no privileged node access.

## 3. TNIP-001 (Resolver) on Tenzro

### 3.1 DID method

Tenzro defines `did:tenzro:`; a W3C DID method registration has been filed and is not yet accepted. TDIP DIDs take three forms:

- `did:tenzro:human:<id>` — a human, derived from the human's ML-DSA-65 key, which is derived in the browser from a passkey (WebAuthn PRF).
- `did:tenzro:machine:<id>` — an autonomous machine, derived from its ML-DSA-65 machine key, held by or sealed to its TPM 2.0 or Secure Enclave.
- `did:tenzro:machine:<root_id>:<id>` — a delegated machine or agent under exactly one root (a human or an autonomous machine).

Identity roots (humans and autonomous machines) also hold an SLH-DSA-SHAKE-192s key; registration and key rotations are signed by both keys. A delegated agent holds no key of its own: its authority is its consensus Terms (section 4.3).

OAN agents MAY reference `did:tenzro:` DIDs directly. A client that resolves only OAN DID methods needs an alias form (`did:tn:` or `did:web:`); Tenzro does not issue one today (section 3.5).

### 3.2 What Tenzro publishes today

Tenzro has no OAN AgentCard producer. It publishes three documents that together carry most AgentCard content:

- **W3C DID Document** per identity, from `tenzro_resolveDidDocument` and the DIF Universal Resolver interface at `GET /1.0/identifiers/:did`. The identity's ML-DSA-65 key appears as a `MlDsa65VerificationKey2026` verification method and its SLH-DSA-SHAKE-192s key, when present, as a `SlhDsaShake192sVerificationKey2026` method, in `authentication` and `assertionMethod`. The `service` list is consensus state, changed by an `IdentityServices` transaction approved by the DID's root, so every node returns the same document.
- **Node DID Document** at `GET /.well-known/did.json` (and `tenzro_nodeDidDocument`): the node's machine DID, keys, iroh endpoint and relays, and its RPC, MCP, A2A and web service URLs.
- **A2A Agent Card** at `GET /.well-known/agent-card.json` on the A2A server: an A2A 1.0 card for the node, carrying a detached JWS whose payload is the RFC 8785 (JCS) canonical form of the card without its `signatures`, signed with the machine's ML-DSA-65 identity key in its TPM or Secure Enclave. A node that cannot sign answers 503 rather than serving an unsigned card.

### 3.3 AgentCard field mapping

| OAN field | Tenzro source |
|---|---|
| `did` | The TDIP DID |
| `version` | No per-identity version counter. The DID's service list is versioned (`tenzro_getDidServices`); key rotations are recorded on the identity |
| `issued_at`, `expires_at` | No counterpart |
| `verification_methods` | DID Document `verificationMethod`: ML-DSA-65, plus SLH-DSA-SHAKE-192s for identity roots. A Secp256k1 key may be published as an EVM account key (external format, not an authority) |
| `authentication` | DID Document `authentication` (the ML-DSA-65 method) |
| `transports` | DID Document `service` entries; for a node, its node DID Document (MCP at `/mcp`, A2A at `/a2a`, plus the iroh ALPNs) |
| `payments` | DID Document `service` entries (for example `SettlementEndpoint`); node surfaces: x402 (wire version 2, with the node's own facilitator at `/facilitator/x402`), MPP, ACP checkout at `/acp/checkout_sessions`, UCP at `/.well-known/ucp`, escrow vouchers, and native TNZO transfers |
| `skills` | No counterpart (section 4) |
| `mesh_pointers` | No per-DID index; stored objects carry their owner DID in the object descriptor (section 5) |
| `validation_refs` | No per-DID index (section 7.4) |
| `also_known_as`, `migrated_from`, `migrated_to` | No counterpart; a key rotation keeps the same DID |
| `signature` | The A2A card is JCS-canonicalized and signed (ML-DSA-65 JWS); DID Documents are not signed documents, their content is consensus state |

### 3.4 Authoritative resolution and revocation

For `did:tenzro:` the authoritative source is consensus state. Every node holds the identities consensus replicated and resolves any registered DID from its own state through `tenzro_resolveIdentity` and `tenzro_resolveDidDocument`; a DID it does not hold is not registered (JSON-RPC error `-32404`), and there is no upstream resolver to trust. The node's Universal Resolver endpoint serves `did:tenzro` and `did:pdis` only.

Revocation is a `RevokeIdentity` transaction carrying the root's approval; every validator re-verifies it, and a root's revocation also revokes the agents it delegated.

For `did:web:`, `did:key:`, and other DID methods carried in an OAN AgentCard, Tenzro has no resolver; a client defers to the underlying method's resolver per TNIP-001 §4.4.

### 3.5 Conformance gaps

- No OAN AgentCard is produced, and nothing is served at `/.well-known/tn/agent-card.json`. The A2A card at `/.well-known/agent-card.json` describes the node, not an individual agent, and follows the A2A schema.
- No `version`, `issued_at` or `expires_at` on identity documents.
- A delegated agent has no key, so it cannot sign a card itself; a card for it would have to be signed by its root or its serving node, which TNIP-001 does not describe.
- OAN verification methods do not yet name ML-DSA-65 or SLH-DSA key types; Tenzro uses `MlDsa65VerificationKey2026` and `SlhDsaShake192sVerificationKey2026`.
- No `did:tn:` or `did:web:` alias is issued for Tenzro identities.

## 4. TNIP-002 (Skills) on Tenzro

### 4.1 What exists

Tenzro has no skill packaging format in the protocol. Two things are close to TNIP-002:

- **OpenClaw skills** (for example TenzroClaw) ship as a directory with a `SKILL.md` whose YAML front matter carries `name`, `version`, `author`, `description` and `tags`, plus tool code.
- **The generic registry** in consensus state holds entries anyone defines and others discover (units of metered work, service types, price cards, applications, harness modules). Each entry has an id, a kind, an owner, versions, the owner's bond, its data, and an anchor: the hash of the harness module that interprets it. The chain never reads an entry's data. `tenzro_listRegistry` lists the standing entries of one kind; `tenzro_getRegistryEntry` reads one entry, at its latest or a named version.

### 4.2 Skill identity

An OpenClaw `SKILL.md` maps onto TNIP-002's `name`, `version`, `author` and `description` fields. A registry entry is addressed by its id and version, and its anchor is a content hash. Neither is the TNIP-002 `<author.did>/<skill.name>@<version>` form.

### 4.3 Loading and execution

A delegated agent's authority is its consensus Terms and nothing else: the scope, per-transaction and per-period limits, counterparties, chains, payment protocols, models and expiry its root approved with a `SetAgentTerms` transaction. The serving node checks every tool or skill invocation against the Terms' `allowed_operations` once it knows what the invocation runs (fetching, web search, file access, sandboxed execution, model inference), and refuses anything unlisted. Payments go through `check_agent_payment` over chain state, and the VM's verdict at execution is final. `tenzro_getAgentTerms` reads an agent's Terms, status and spend against each limit.

There are no node-side spending policies or other authority stores beside the Terms. This satisfies the TNIP-002 §4.5 rule that a skill requiring a capability the agent was not granted MUST NOT execute, for invocations that pass through a Tenzro node.

### 4.4 Conformance gaps

- No SKILL.toml manifest is produced or consumed.
- No skill body archive (tar, hashed uncompressed).
- No sandbox or runtime-requirements declaration in the TNIP-002 form.
- Skill identity is not DID-scoped.

## 5. TNIP-003 (Mesh) on Tenzro

### 5.1 Storage node implementation

`tenzro-storage-provider` turns the iroh content-addressed transport into a paid storage service:

- **Redundancy:** systematic Reed-Solomon over GF(2^8), `k` data shards plus `m` parity shards; any `k` of `k + m` reconstruct the object. The store call defaults to `k = 4, m = 2` and the caller may choose others. Plain replication is the `k = 1` case.
- **Placement:** rendezvous (HRW) hashing, so shards self-select onto independent providers with no coordinator. A buyer may restrict placement to listed jurisdictions or operators; when fewer holders qualify than the scheme needs, fewer copies are made and none outside the constraint.
- **Possession proofs:** each shard is cut into 1 KiB chunks committed as a Merkle root recorded in the object descriptor. A fresh nonce selects the chunk positions to prove; the provider returns those chunks with Merkle paths, and the verifier checks them against the committed roots without downloading a shard. Validators send these challenges as part of their hourly SLA probes.
- **Access control:** every object carries an access policy (`public`, `owner_only`, `did_allowlist`, `capability_required`), optionally with encryption at rest under one wrapped data key per authorized DID.

Per TNIP-003 §4.9, this is one valid implementation; nothing in the spec privileges it.

### 5.2 MeshNodeCard

There is no MeshNodeCard. `tenzro_listStorageProviders` lists the providers a node has heard announce storage, with their standing; `tenzro_listProviders` and `tenzro_getProviderStats` cover providers generally. Pricing is a fixed rate per byte-epoch set by the provider, with optional per-class read prices (`hot`, `warm`, `cold`).

### 5.3 AttestationRequest and MeshReceipt

| OAN type | Tenzro counterpart |
|---|---|
| `AttestationRequest` | The renter buys a storage compute claim: the provider offers a `ComputeClaim` that commits the object's descriptor digest (SHA-256 of the object descriptor) with collateral and an hourly strike; the renter accepts it, paying into the claim's vault. The claim settles hour by hour on validators' availability verdicts |
| `MeshReceipt` | `tenzro_getStorageHoldingReceipt` returns a holder's signed receipt for the shards it holds: the object, the shard commitments, the holder's machine DID, operator, declared region and jurisdiction, the placement constraint digest and the time |
| Proof scheme `pdp-v1` | Tenzro's own chunk-sampling possession proof (section 5.1); not the Filecoin PDP protocol |
| Proof scheme `por-redstuff-v1` | Not implemented |

### 5.4 Replication factor

The number of copies follows the redundancy scheme the object was stored under. Holders select themselves by rendezvous ranking over current membership and standing, and every hour the storing node re-announces the object's shards so a lost holder is replaced. Tenzro does not verify that holders belong to independent operator domains beyond the operator restriction a buyer may set.

### 5.5 Conformance gaps

- No MeshNodeCard publication.
- No AttestationRequest or MeshReceipt in the OAN wire form; payment is a compute claim, not a payment proof attached to a request.
- Neither `pdp-v1` (as specified by Filecoin) nor `por-redstuff-v1` is implemented.
- No enforcement of `replication_factor` across independent operator domains.

## 6. TNIP-004 (Discover) on Tenzro

### 6.1 What exists

Tenzro has no Discover index, no DiscoverIndexCard and no natural-language query endpoint. Listing surfaces exist:

- `tenzro_listModels`, `tenzro_discoverModels` (free-text, modality and serving-status filters) and `tenzro_listModelEndpoints` over `tenzro-model`'s `ModelRegistry`.
- `tenzro_listProviders`, with each provider's region, jurisdiction, served models, live load and the kind of hardware holding its identity key.
- `tenzro_listRegistry` over the generic registry, by kind, unranked.
- `tenzro_listIdentities` over the identities a node holds.

`tenzro-model` serves text-embedding models (for example Qwen3-Embedding, with Matryoshka truncation for models that support it) through its `TextEmbeddingRuntime`, which a Discover index could use; nothing in Tenzro builds such an index today.

### 6.2 Verifiability

Tenzro's unified binary state trie gives every block a state root, and `tenzro_getStateProof` serves inclusion and absence proofs against it. This covers data in consensus state (identities, registry entries), not a Discover corpus.

### 6.3 Conformance gaps

- No Discover index, index card, or query endpoint.
- No corpus root signing or Merkle proofs for query results.

## 7. TNIP-005 (Validation) on Tenzro

### 7.1 Validation modes

| OAN mode | Tenzro implementation |
|---|---|
| `tee-attested` | `tenzro-tee`: Intel TDX (through `dcap-qvl`, with collateral), AMD SEV-SNP (VCEK, ASK, ARK chain, debug refused, VMPL 0), AWS Nitro (COSE_Sign1 ES384 to the pinned root), and NVIDIA GPU confidential computing only as a composite with a verified TDX or SEV-SNP leg. Freshness comes from a verifier-issued single-use nonce (`tenzro_teeAttestationChallenge`, `tenzro_verifyTeeAttestation`), and the hardware-signed report data must equal the expected binding |
| `zk-proven` | `tenzro-zk`: two circuits, `identity` and `settlement`, each proving `digest == SHA3-256(domain ‖ witness)` with public inputs `[digest, binding]`. Three proof systems from two implementations: `koala-bear-sha256-fri` and `goldilocks-blake3-fri` (Plonky3 STARKs) and `halo2-ipa-pasta` (Halo2). A statement is accepted only when it verifies in every system. There is no inference circuit |
| `optimistic` | Native for inference at the `optimistic` verification level: a sampled share of answers (governed `inference.optimistic.sample_bps`) is checked on another provider serving the same model (`tenzro_verifyInferenceCommitment` checks a completion's decode commitment; modality calls are re-executed). A failed check is filed as an `InferenceFault` transaction within the governed challenge window (`inference.optimistic.window_ms`); bonded validators check it and attest, and an upheld fault penalizes the provider's compute bond into the insurance pool. The serving node must hold an active compute bond |
| `restaked` | Not implemented, and receipts from external restaking networks are not accepted |

### 7.2 Records Tenzro produces

Tenzro has no ValidationRecord type. Its verification evidence takes these forms:

- **ZK attestations in consensus state.** An `AttestZkProof` transaction carries a proof envelope; every validator runs the verifier during block execution and records the proof's commitment in the storage of the `ZK_VERIFY` precompile at `0x1011`. The proof commitment is `SHA-256(circuit_id ‖ proof_bytes ‖ Σ(len_le(pi) ‖ pi))` with a 4-byte little-endian length per public input, which matches TNIP-005 §4.4. The precompile itself answers `statementSystems(bytes32 statement)`: the number of distinct proof systems with an attested proof of a statement, keyed by a separate, domain-separated statement commitment over the circuit id and public inputs. It never parses a proof. A verdict route in which validators verify off block and attest by stake is defined behind a governance activation epoch.
- **TEE verification on the EVM.** The `TEE_VERIFY` precompile at `0x1010` verifies a report against a caller-supplied binding at the block timestamp and returns a boolean. It records nothing.
- **Signed inference receipts.** A serving node signs a receipt with its hardware identity key over the model id and `model_hash`, the engine, the serving `machine_did`, a nonce, the `input_commitment`, the `output_hash`, the billable units, the sampling parameters, and the decode commitment hash when one was produced; at the `tee` level it also carries the attestation report. `tenzro_verifyInferenceReceipt` checks a receipt on its own. These fields map onto TNIP-005 §4.7a `inference_evidence` (`model_id`, `model_hash`, `prompt_hash` ← `input_commitment`, `output_hash`, token counts, `provider_did` ← `machine_did`).
- **Inference faults** (section 7.1) are consensus records with the receipt, the dispute and the validators' verdict.

The verification endpoints are also served over HTTP (`POST /verify/zk-proof`, `/verify/tee-attestation`, `/verify/inference`, `/verify/settlement`) and as MCP tools.

### 7.3 Settlement leg

Tenzro's settlement primitives can supply the reference a ValidationRecord's settlement leg needs:

- An on-chain TNZO transfer or settlement on the Tenzro ledger (CAIP-2 `tenzro:<chain_id>`, `tenzro:13380` on the public testnet).
- An x402 payment, whose `PAYMENT-RESPONSE.transaction` is the ledger transaction the node saw executed.
- An MPP receipt and session.
- An escrow voucher claim (`ClaimEscrow`) or hash-locked claim (`ClaimEscrowPreimage`).
- An ACP or UCP checkout session completed through the node's facilitator.

AP2 mandates never grant authority on Tenzro: a mandate can only narrow what the paying agent's consensus Terms already allow. Inference receipts do not embed a settlement reference.

### 7.4 Where records live

- ZK attestations: `ZK_VERIFY` precompile storage, in consensus state and the state root.
- Inference faults and their verdicts: consensus state.
- Inference receipts: held by the caller; the node keeps no copy.
- The canonical ERC-8004 registries (`IdentityRegistry`, `ReputationRegistry`, `ValidationRegistry`) are predeployed EVM contracts at genesis, at the addresses of the upstream reference deployment. The node mirrors machine registrations into `IdentityRegistry`; it writes nothing to `ValidationRegistry`, which any EVM caller may use.

There is no `ValidationRegistry` precompile and no `ZkCommitmentRegistry` component; TNIP-005 §4.8's reference to them is out of date.

### 7.5 Conformance gaps

- No ValidationRecord envelope (record id, requester DID, work hash, transport refs, validator DID and signature).
- Tenzro's proof system identifiers (`koala-bear-sha256-fri`, `goldilocks-blake3-fri`, `halo2-ipa-pasta`) are not in TNIP-005's list and would need registering.
- Optimistic validation is native for inference only; there is no general-purpose dispute protocol for other work kinds, and no public `challenge_endpoint` in the OAN form.
- No `restaked` mode.
- Inference receipts carry no settlement reference.

## 8. TNIP-006 (Federation) on Tenzro

### 8.1 Status

Tenzro has no federation participant. Nearby substrate:

- iroh-gossip topics such as `tenzro/models`, `tenzro/providers` and `tenzro/status` carry Tenzro-native announcements. An OAN feed would be a new topic or HTTP endpoint.
- Identities and registry entries are consensus state with a state root, from which a RegistryManifest could be built.

### 8.2 Conformance gaps

- RegistryManifest publication.
- Feed endpoint (`json-seq` per RFC 7464).
- Pull and push subscriber loops.
- Federation with the MCP Registry, AGNTCY Agent Directory, or ENS.

This is the largest gap. TNIP-006 §7 describes a reference participant as a small service.

## 9. Wire-format adoption

The OAN wire schemas live at `spec/wire/*.schema.json`. What each would take on Tenzro:

| Wire type | Adoption |
|---|---|
| `agent-card.schema.json` | New projector from the TDIP DID Document, Terms and node surfaces to an AgentCard, signed under JCS. |
| `skill-manifest.schema.json` | New exporter, from `SKILL.md` front matter or registry entries. |
| `mesh-node-card.schema.json` | New exporter from the storage provider's announcement and pricing. |
| `attestation-request.schema.json` | No structural counterpart; would wrap a storage compute claim. |
| `mesh-receipt.schema.json` | Closest counterpart is the storage holding receipt; field alignment needed. |
| `index-card.schema.json` | New, with a Discover index. |
| `discover-query.schema.json` / `discover-response.schema.json` | New. |
| `validation-record.schema.json` | New envelope over ZK attestations, TEE verification results, inference receipts and inference faults. |
| `registry-manifest.schema.json` / `feed-entry.schema.json` | New. |

## 10. Coordination between repos

The OAN repository (`tenzro/open-agent-network`) is the spec authority. The Tenzro repository (`tenzro/tenzro-network`) is one implementation.

- The OAN repo MUST NOT reach into Tenzro source. OAN specs are independent.
- The Tenzro repo MAY ship a pointer back to the OAN specs. This is informational, not normative for OAN.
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
