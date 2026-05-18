# The Open Agent Network

**A protocol family for the agent-native internet.**

Status: Draft, pre-publication.
Steward: Tenzro Foundation.
Reference implementation: Tenzro Network.
License: Apache-2.0.
Date: 2026-05.

---

## Abstract

The Open Agent Network (OAN) provides the full governance framework — and its reference implementation — for a hybrid human + agent coexisting network. As a protocol family, OAN specifies six substrate primitives (Resolver, Skills, Mesh, Discover, Validation, Federation) that together cover naming, portable procedural memory, decentralized hosting, conversational discovery, verifiable agent work, and cross-registry mirroring; five composition layers (Handles, Compute, Memory, Credentials, Auth) that build on the substrate; and an identity tier (Identity, Delegation, Knowledge, Marketplace, Consensus, and chain-specific bindings to Tenzro, Tempo, Canton, EVM, Solana, and x402) that defines the human-guardian / autonomous-agent model. OAN does not replace MCP or A2A; it standardizes the surrounding web. **Tenzro Network** is OAN's reference implementation: the first protocol where the full agent loop — discover model, discover skill, discover task, access resource, pay for it — is wire-level, not application-level. It is fully usable today with the latest protocol support, demonstrating wire-level conformance to the OAN specifications. The unique claim is that OAN is the first specification for the agent web architected from day one to satisfy the five properties of an internet — permissionless participation, federated economics, multi-vendor interop, end-to-end principle, and survival without any single operator — and the first to ship that specification together with a working open-source reference implementation that exercises every layer.

---

## 1. Introduction

### 1.1 What this paper argues

The agentic web of 2026 has the substrate of a platform, not the substrate of an internet. Transport between agents and tools is converging on Model Context Protocol (MCP, donated to the Linux Foundation Agentic AI Foundation in late 2025) and Agent-to-Agent protocol (A2A, donated to the Linux Foundation in mid-2025). Identity, reputation, and validation now have an Ethereum-mainnet primitive in ERC-8004 (live 2026-01-29). Payments for agent commerce have at least four converging proposals: AP2, x402, MPP, and ACP. Decentralized data and storage primitives — Walrus, Filecoin PDP, Arweave, Codex — are individually mature.

Each of these efforts is genuine open source. Each is also single-vendor governed at launch, with at most one or two of the layers covered by any one specification. None of the existing efforts, taken as a whole or in combination, satisfies the five properties that distinguish an internet from a platform.

This paper proposes the Open Agent Network (OAN) — a single coherent protocol family covering naming, skills, hosting, discovery, validation, federation, and the identity / delegation / settlement bindings that connect them to concrete chains — explicitly designed to satisfy all five internet properties from day one. It names the entities that make the design work (a vendor-neutral steward, a reference implementation, a conformance test suite, a wire-level neutrality invariant) and shows how a working agent web can be assembled from existing primitives plus the OAN specifications.

### 1.2 What an internet is

The web of the 1990s did not become the internet by accident, and not every successful protocol becomes an internet. HTTP, DNS, BGP, SMTP, and IRC are internet-class protocols. Skype, AOL, AIM, BBM, MSN, and almost every walled-garden messaging system are not, even though several of them carried more traffic than the early web.

Five properties separate the two. They are not a marketing checklist; they are a forensic test. Take any one away and the result is a network, a platform, or a protocol — not an internet.

1. **Permissionless participation.** Anyone may run a node, publish content, or build a client without a gatekeeper's approval. The protocol's identity layer issues names; it does not authorize their use.
2. **Federated economics.** Value flows directly between participants. Money is a wire-level property of the protocol, not a third-party clearinghouse bolted on. The substrate charges only for substrate-level work (consensus, settlement, routing).
3. **Multi-vendor by construction.** Wire-level interop. The specification names what goes on the wire; any implementation that conforms can interoperate with any other. No single implementation can starve the others.
4. **End-to-end principle.** The substrate is dumb; intelligence lives at the edges. The substrate provides naming, routing, integrity, and (for the agent web) settlement and verification. Applications provide everything else.
5. **Survival without any single operator.** If the largest implementer disappears, the network keeps working. The web survives the disappearance of any company. Bitcoin survives the disappearance of any exchange. An internet does not have a kill-switch operator.

The web of 1995 satisfied all five. Most agentic-web efforts of 2025 and 2026 satisfy two or three. ERC-8004 comes the closest because it is on a public chain, but ERC-8004 covers only identity, reputation, and validation — not the full surface. The remaining layers (names, skills, hosting, discovery, federation) are still in the platform regime.

### 1.3 The unique claim

OAN is the first specification for the agent web designed to satisfy all five properties simultaneously. Each individual layer of OAN has prior art; the unification under a single protocol family with the five-property invariant as a hard constraint does not exist anywhere else as a published spec.

Three further claims distinguish OAN from the surrounding 2026 landscape:

1. **OAN is a full governance framework, not a paper-only spec body.** The specifications (TNIP-001..022), the reference implementation (Tenzro Network), the conformance criteria, and the steward (Tenzro Foundation) are published together and evolve together. Conformance is demonstrated by the running implementation; the wire stays open for other implementations. This is the IETF + reference-implementation pattern (BIND for DNS, Apache for HTTP), not the consortium-paper pattern.

2. **OAN is for hybrid human + agent coexistence, not for agents alone.** Most "agent network" pitches in 2026 assume the human disappears once the agent is spawned — humans become a UI concern, not a peer identity class. OAN does the opposite: three identity classes (human / delegated_agent / autonomous_agent) are first-class at the wire (TNIP-001); human-in-the-loop escalation is a wire primitive on every payment and high-stakes action (TNIP-013 §4.4); guardian-quorum recovery is a wire primitive on every session rotation (TNIP-022 SessionRotationProof). Delegation is the bridge: humans delegate scoped authority to agents; agents escalate back to humans at hard limits. Both directions are wire-level, not adapter-layer.

3. **The reference implementation closes the full agent loop today.** Tenzro Network is the first protocol where an agent can discover a model, discover a skill, discover a task, access the resource, and pay for it — all through one decentralized protocol surface, with one identity, one wallet, and one settlement substrate. Other decentralized stacks (0G, ICP, NEAR AI Cloud, Bittensor, Akash, Ritual, Gensyn) own one to four of these capabilities; an agent built on any of them still requires four other vendors to close the loop. Centralized stacks (AWS Bedrock AgentCore, GCP Vertex AI Agents) close the loop but forfeit decentralization. OAN, as implemented by Tenzro Network, is the only stack that does both.

The rest of this paper is the argument for these claims and the architecture that makes them shippable.

---

## 2. The 1995 → 2026 analogy

The web of 1995 standardized hypertext (HTML), naming (DNS), and transport (HTTP/TLS) so that anyone could publish a website. The agent web of 2026 needs the same primitives, plus a few that the 1995 web punted on (most importantly, payments).

| Web (1990s) | OAN (2026) |
|---|---|
| DNS | **OAN Resolver** — DID → AgentCard resolution |
| HTML | **OAN Skills** — portable procedural-memory format |
| HTTP / TLS | **MCP / A2A** — message transport (already standardized; OAN layers on top) |
| Web hosting | **OAN Mesh** — decentralized hosting + memory |
| Search engines | **OAN Discover** — conversational discovery across the agent web |
| Trust seals / CAs | **OAN Validation** — verifiable agent work via TEE / ZK / optimistic / restaked proofs |
| Web rings / directories | **OAN Federation** — cross-registry mirroring |
| (none — payments bolted on later) | **AP2 / x402 / MPP / ACP** — payments are wire-level |

The analogy is not decorative. The 1990s web shipped without payments and the consequence was thirty years of payment processors taking 3% of every transaction. The agent web of 2026 has a chance to ship with payments as a wire-level property of the protocol — every AgentCard advertises payment endpoints, every Mesh storage receipt embeds the payment proof, every Discover result carries pricing. OAN takes that chance.

OAN does not invent transport. MCP (agent ↔ tools) and A2A (agent ↔ agent) are the transport layers; they are referenced normatively but not redefined. OAN is the *web around them* — the names, the skills, the hosting, the discovery, the trust, the federation.

### 2.1 Payments were never wire-level on the human web

The omission of payments from HTTP/1.0 was structural, not accidental. The web's payment surface — card networks (Visa, Mastercard), 3-D Secure, OTP step-up, biometric confirmation, browser address-bar trust indicators — assumes a human in the loop at the moment of authorization. The user types the CVV, taps the phone, approves the prompt. Recurring billing, push provisioning, and tokenized cards (Apple Pay, Google Pay, Click to Pay) are sophisticated wrappers around the same assumption: a human consents, the consent is captured, the captured consent is replayed. Strip the human and the system has no model of what happened.

AP2 (Google, 2025), x402 (Coinbase, 2025), MPP (Stripe + Tempo, 2025), and ACP (Visa Tap to Pay for AI Agents and Mastercard Agent Pay, 2026) are retrofits — patches that bolt agent-initiated, agent-authorized payment semantics on top of rails built for humans. They are real and shipping, and OAN profiles them. But none of them existed when HTTP was designed. The agent web does not have to repeat the omission. OAN puts payment endpoints on the AgentCard (TNIP-001) so that a discovery result, a Mesh receipt, and an inference response all carry the cost and the settlement instruction in the same envelope as the data — payable in TNZO natively, or via any of the profiled secondary protocols.

---

## 3. The specifications

OAN is a protocol family, not a single protocol. The specifications are independently versionable and independently implementable. An implementation may conform to any subset, and `implementations/<impl>.md` records which subsets each known implementation has reached.

The family is three tiers: the **substrate** (TNIP-001 through TNIP-006) defines the wire-level primitives — naming, skills, hosting, search, validation, federation. The **composition** layer (TNIP-007 through TNIP-011) builds on the substrate to add human-readable handles, compute provider cards, agent memory, credential profiles, and delegated authority. The **identity** layer (TNIP-012 through TNIP-022) defines the guardian-agent hierarchy, spending policies, knowledge graph, intelligence marketplace, multi-agent consensus, and the chain-specific bindings (Tenzro, Tempo, Canton, EVM, Solana, x402) that anchor identities to concrete settlement substrates. Substrate is necessary; composition is what makes the substrate usable in production; identity is what binds agents to verifiable real-world principals and payment rails.

The substrate (§3.1–3.6) and composition (§3.7–3.11) layers are summarized below. The identity tier (TNIP-012..022) is summarized in Appendix B; its detailed motivation appears in the individual specs and is out of scope for the substrate-focused argument of §5.

### 3.1 TNIP-001 — Resolver (Agent-DNS, DID resolution)

**Problem.** Agents need globally addressable names. DNS is too coarse (a domain is not an agent) and too centralized (registrars gate registration). Three competing IETF drafts (ANS by OWASP, DNS-AID by Infoblox, AgentDNS by China Telecom) approach the problem from different angles. None has won. The W3C DID Working Group has standardized the data model (`did:*`) and produced a long list of methods (`did:web`, `did:dht`, `did:ion`, `did:peer`, `did:key`, plus blockchain-specific methods). What is missing is a single specification that says "given any DID, resolve it to an AgentCard — the operational record an agent needs to be reachable, executable, and payable."

**Solution.** OAN Resolver specifies the DID-to-AgentCard resolution interface. The protocol DID method is `did:tn:`, but resolvers MUST handle adapter resolution for at least `did:web`, `did:dht`, `did:key`, and any blockchain DID method registered with W3C. The AgentCard is a JSON document published at `/.well-known/tn/agent-card.json` (layered on top of A2A's `/.well-known/agent-card.json` via content-type negotiation; an A2A AgentCard is a valid OAN AgentCard with the OAN extensions absent). The AgentCard carries: the DID, the public keys, the supported transports (MCP / A2A endpoints), the supported payment protocols (AP2 / x402 / MPP / ACP endpoints), the skill manifest URI, the mesh storage pointers, the validation registry references, and a signature.

Five MUSTs make Resolver "internet-class":

1. The resolver MUST resolve adapter DIDs, not just `did:tn:`.
2. The AgentCard MUST be a JSON Schema-validated document; non-conforming cards MUST be rejected.
3. Publishing an AgentCard MUST NOT require registration with any party, including Tenzro Foundation; resolution MUST work over plain HTTPS at a well-known path or any DID-method-defined location.
4. The resolver MUST surface signature failure as a hard error; an unsigned AgentCard MUST NOT resolve.
5. The resolver MUST be implementable as a stateless HTTP service with no protocol-mandated index; indexing is the job of Discover (TNIP-004) and is not Resolver's concern.

### 3.2 TNIP-002 — Skills (portable procedural memory)

**Problem.** Anthropic's Agent Skills (released late 2025) showed that procedural memory — "how to do task X, packaged as a structured artifact an agent can load on demand" — is the right unit of agent capability. The Skills format is good. It is also single-vendor: an Anthropic Skill loads into Claude Code; nothing else. Cursor Rules, Cline custom instructions, GitHub Copilot Skills, and a half-dozen vendor-specific formats cover the same ground with incompatible packaging.

**Solution.** OAN Skills specifies a portable skill manifest format. A skill is a directory with a `SKILL.toml` manifest, a `README.md` for human consumption, and a `tools/` and `prompts/` subtree. Manifests carry name, version (semver), license (Apache-2.0 / MIT / CC-BY / proprietary; OAN Mesh hosting MUST refuse non-Apache-compatible licenses), inputs (JSON Schema), outputs (JSON Schema), required transports (MCP / A2A), required payments (AP2 / x402 / MPP / ACP / none), and a content-addressed hash of the skill body. The skill manifest schema is published at `spec/wire/skill-manifest.schema.json`.

Five MUSTs:

1. A skill manifest MUST validate against the JSON Schema; non-conforming skills MUST NOT be loaded.
2. A skill MUST be addressable by `<did>/<skill-name>@<version>` and by content hash.
3. A skill manifest MUST declare its license; agents MUST refuse to load skills whose license is incompatible with their deployment context.
4. A skill MUST NOT execute on load; execution is gated on the agent's policy engine (delegation scope, payment authorization, validation requirement).
5. A skill MUST be runnable on at least two independent agent runtimes for the spec to advance from Draft to Proposed.

### 3.3 TNIP-003 — Mesh (decentralized hosting)

**Problem.** Agents need somewhere to put their data. Today that "somewhere" is S3, Pinecone, Postgres-on-RDS, or a vendor's vector database. Decentralized storage primitives exist (Walrus, Filecoin PDP, Arweave, Codex, IPFS) but none are agent-data-specific. None compose with agent identity (ERC-8004 / OAN Resolver), agent payments (AP2 / x402 / MPP), or agent verification (OAN Validation). None have a discovery layer.

**Solution.** OAN Mesh specifies a content-addressed, attested, paid hosting primitive for agent data. A storage node accepts a blob plus an `AttestationRequest` (a signed claim from the publisher: "this blob is associated with DID *X*, has retention horizon *Y*, and is paid for via payment proof *Z*"). The node returns a `MeshReceipt` carrying the blob's content hash, the storage commitment (a signed promise to retain for the requested horizon), the storage proof scheme (proof-of-data-possession via challenge-response, or erasure-coded proof-of-retrievability per Walrus's Red Stuff), and the node's signature. Mesh receipts are first-class objects on Validation (TNIP-005) and indexed by Discover (TNIP-004).

Mesh is a spec, not an implementation. An implementation MAY layer Mesh on top of Walrus, Filecoin, Arweave, IPFS+Filecoin, Codex, or a custom substrate, provided the receipt format and proof verification interface conform. The reference implementation (Tenzro Mesh) is RocksDB-backed, content-addressed, erasure-coded across the Tenzro validator set, with proof-of-storage challenges and TNZO-denominated payment.

Five MUSTs:

1. A Mesh node MUST publish a `MeshNodeCard` analogous to AgentCard, advertising its supported proof scheme, retention horizons, and payment endpoints.
2. A Mesh blob MUST be content-addressed (SHA-256 minimum); the receipt MUST bind blob hash to the storage commitment.
3. A Mesh node MUST be replaceable: an agent's data MUST NOT depend on a single Mesh node remaining online. The spec defines a minimum replication factor (3 by default) and an erasure-code option (Reed–Solomon `k=4, m=2` minimum).
4. A Mesh receipt's payment proof MUST be one of the OAN-recognized payment protocols; receipts paid out-of-band (invoice, ACH, etc.) MUST NOT be valid OAN Mesh receipts.
5. A Mesh implementation MUST publish a conformance vector set demonstrating retrievability across at least two independent operator domains.

### 3.4 TNIP-004 — Discover (conversational discovery)

**Problem.** The agent web needs search. Perplexity, Exa, You.com, and Anthropic's Skills-aware search demonstrate that conversational, citation-grounded retrieval is the right interface for agentic content. All of them are centralized. None are agent-native (they index web pages and PDFs, not AgentCards, skill manifests, or Mesh blobs). MCP Registry, AGNTCY Agent Directory, Smithery, Glama, and PulseMCP each maintain partial indices of the agent web; none federate normatively.

**Solution.** OAN Discover specifies a conversational discovery protocol: a query is a natural-language string plus optional structured filters (skill category, payment requirement, license, validation requirement, modality), and a response is a ranked list of `DiscoverResult` objects each carrying a DID, an excerpt, a citation set, a pricing summary, a validation summary, and a signature from the index operator. Indices are publishable; any node MAY operate one. A reference index publishes its corpus root as a Merkle commitment and supports verifiable queries (the response includes a Merkle proof binding the result to the corpus root, so a client can verify the index did not silently censor results).

Discover is the layer that makes the agent web feel like the web. A user types "find an agent that can settle a Canton DAML trade against an Ethereum USDC payment," and Discover returns a ranked list of agents (with DIDs), each with a price quote and a validation history. The user clicks; the agent runs.

Five MUSTs:

1. Discover queries MUST accept structured filters; pure-natural-language-only indices do not conform.
2. Discover results MUST be signed by the index operator; unsigned results are not OAN Discover results.
3. Discover responses MUST include a citation set pointing to the source AgentCards, skill manifests, or Mesh blobs; responses without citations do not conform.
4. Discover MUST NOT mandate a single canonical index; the protocol is a query interface, not a registry.
5. A Discover index MUST publish its inclusion criteria (what it does and does not index, on what schedule, with what filtering rules).

### 3.5 TNIP-005 — Validation (verifiable agent work)

**Problem.** When an agent does work — runs an inference, settles a payment, executes a skill — how does anyone know the work was done correctly? Today: trust the operator. ERC-8004 added a Validation Registry on Ethereum that records validators' attestations to specific work products. EigenLayer AVS, Phala TEE, EZKL ZK-of-inference, Marlin Oyster, Risc Zero Bonsai, Lagrange DeepProve, Arbitrum BoLD optimistic verification all provide raw verification primitives. What is missing is a single spec that says "here is how an OAN-conformant implementation records, verifies, and disputes agent work."

**Solution.** OAN Validation specifies a verification record format and a four-mode verification framework. A `ValidationRecord` carries: the DID of the agent that did the work, the DID of the agent or principal that requested it, the work hash, the validation mode, the validator's attestation, and a settlement leg. The four modes are:

- **TEE-attested.** The work was done inside a hardware-attested enclave (Intel TDX, AMD SEV-SNP, AWS Nitro, NVIDIA confidential computing). The attestation is the validation.
- **ZK-proven.** The work has a zero-knowledge proof of correctness (EZKL for inference, Risc Zero for general computation, Plonky3 for native AIRs). The proof is the validation.
- **Optimistic.** The work is published with a challenge window. If no challenge arrives, the work is valid; if a challenge arrives, the validation goes to a dispute resolution protocol (Arbitrum BoLD model).
- **Restaked.** The work is attested by a quorum of restaked operators (EigenLayer AVS, EigenAI, EigenCompute model). Slashing on misbehavior bonds the attestation.

A ValidationRecord MUST declare which mode it uses; conforming verifiers MUST run the mode-appropriate verification. The spec does not pick a winner among the four modes — different work products warrant different modes (an inference call with a privacy constraint warrants TEE; a cross-chain settlement warrants ZK or restaked; a skill run with a small dispute window warrants optimistic).

Five MUSTs:

1. A ValidationRecord MUST be addressable by the work hash and signed by the validator.
2. The spec MUST accept evidence from any TEE / ZK / optimistic-AVS / restaked provider; no single verifier vendor is structurally privileged.
3. A ValidationRecord MUST embed or reference the underlying transport messages (MCP / A2A) so the work can be reproduced.
4. The dispute resolution interface MUST be implementable on at least two independent settlement chains (the Tenzro reference implementation uses TNZO; an Ethereum implementation MAY use mainnet ETH; a Canton implementation MAY use CIP-56 holdings).
5. A ValidationRecord MUST carry a settlement leg referencing one of the OAN-recognized payment protocols.

### 3.6 TNIP-006 — Federation (cross-registry mirror)

**Problem.** The agent web has many partial registries (MCP Registry, AGNTCY Agent Directory, Smithery, Glama, PulseMCP, ENS subdomains, ERC-8004 identity contracts, OAN Discover indices). Without a federation protocol, each registry sees a partial slice and the user experience is fragmented. Without a protocol, federation degrades to bilateral scraping — fragile, lossy, and centralizing toward whoever scrapes the hardest.

**Solution.** OAN Federation specifies a pull-and-push mirroring protocol between registries. A registry publishes a `RegistryManifest` advertising its corpus root (a Merkle root over its entries), its update feed (an append-only log of inserts/updates/removes, signed), and its mirror policy (what it will accept from other registries on push). A federation pull subscribes to another registry's update feed and applies entries that match local inclusion criteria. A federation push offers entries to another registry, which accepts or rejects based on its policy.

The result: a user querying any conformant Discover index sees a substantial federated view of the agent web. No single registry is the entry point.

Five MUSTs:

1. A registry MUST publish its inclusion criteria; opaque inclusion is not federable.
2. A registry MUST NOT silently transform mirrored entries; the federation log MUST preserve the original signature.
3. A registry MUST honor revocation in both directions; federated removes are first-class.
4. A registry MUST be implementable atop an existing registry (MCP Registry, AGNTCY) without rewriting its storage layer; Federation is a protocol veneer, not a storage spec.
5. The conformance test suite MUST exercise federation across at least two implementations.

### 3.7 TNIP-007 — Handles (human-readable agent names)

**Problem.** DIDs are stable but unreadable. A user wishing to interact with an agent today has nowhere good to type its name; pasting a UUID-form DID is the agent-web equivalent of pasting an IPv6 address.

**Solution.** OAN Handles specifies the address-bar primitive: a human-readable name of the form `name@root` that resolves to a DID. Three resolution roots compose: DNS-rooted (via SVCB records, RFC 9460), on-chain-rooted (via a Handle Registry contract, with ENS-bridge support), and federation-rooted (via a HandleRootCard published at a well-known location). Handles are bidirectionally bound: an AgentCard's `handles[]` array asserts which handles the agent claims, and a handle is authoritative only when its DID's AgentCard claims it back.

This is distinct from Discover (TNIP-004). Handles answer "I know who I want." Discover answers "describe what I need." Both primitives are agent-web-native; neither subsumes the other.

### 3.8 TNIP-008 — Compute (provider cards)

**Problem.** The agent web requires inference. Today every inference vendor exposes a proprietary API; none compose with agent identity, payment, or verification. A discovery index has no way to filter "providers offering Llama 3 70B with TEE attestation under $X/Mtoken in eu-west."

**Solution.** OAN Compute specifies a ProviderCard format. A provider publishes its DID, its model offerings (model_id, model_hash, modalities, max context, quantization, tool-use class, eval references), its accelerator capacity, its price schedule per modality and tier, its latency SLA, its supported regions, its attestation modes (composing with TNIP-005), its inference locality policy, and its transport endpoints (OpenAI-compat, Anthropic Messages, MCP, A2A, gRPC, native). DiscoverQuery (TNIP-004) gains a `filters.compute` block; ValidationRecord (TNIP-005) gains an `inference_evidence` block that binds outputs to provider+model+prompt.

### 3.9 TNIP-009 — Memory (typed agent memory)

**Problem.** Agents need memory: facts they have learned, episodes they have experienced, procedures they have refined, scratch state for an in-flight task. Today these all live in vendor-specific stores with vendor-specific access controls. Cross-agent collaboration requires either copying the memory (wasteful) or proprietary connectors (lock-in).

**Solution.** OAN Memory specifies four memory kinds (`episodic`, `semantic`, `procedural`, `scratchpad`), each with a `MemoryRecord` carrying controller DID, agent DID, retention policy, body reference (a Mesh CID), embeddings, links, an ACL (per TNIP-011 UCAN delegations), and provenance (linking to ValidationRecords). A `MemoryIndexCard` per agent advertises memory entry-points. The spec includes a normative subject-redaction path that operates even against the controller's wishes — the data subject's right of deletion.

### 3.10 TNIP-010 — Credentials (selective disclosure)

**Problem.** Agents must present credentials to one another and to third parties: KYC for a settlement, age for a regulated query, jurisdictional residency for a privacy-bound interaction. The standard primitive is Verifiable Credentials, but VC alone leaks more than necessary; a settlement counterparty asking for jurisdictional residency does not need to learn the agent's birth date.

**Solution.** OAN Credentials profiles VCDM 2.0 with the `eddsa-jcs-2022` Data Integrity suite, plus SD-JWT VC for selective disclosure of JWT-encoded VCs, plus the BBS+ Cryptosuite for arbitrary-attribute selective disclosure with unlinkability. AgentCards gain a `credentials[]` array; ProviderCards gain `credential_requirements[]` per model offering. A `RedactedAgentCard` mechanism produces SD-JWT-VC-based or BBS+-derived-proof-based redacted versions of an AgentCard for privacy-preserving disclosure.

### 3.11 TNIP-011 — Auth (delegated authority)

**Problem.** Agents delegate constantly. A user delegates to an assistant; the assistant delegates to a search agent; the search agent delegates to a payment agent. Each delegation is a scoped, time-bounded grant of authority. Today these are bolted on with bearer tokens, OAuth scopes, or proprietary token schemes. None compose across organization boundaries.

**Solution.** OAN Auth profiles UCAN 1.0. A capability is `(resource, ability, caveats)` where resources use the `oan://` scheme namespaced by spec ID. Abilities are REST-like (`read`, `write`, `invoke`, `delegate`, `revoke`). Caveats are conjunctive: `nbf`/`exp`, `nnc`, `max_uses`, `max_amount`, `chain` (CAIP-2), `region`, `audience`. A capability chain is a sequence of UCANs where each successor's capabilities are a subset of its predecessor's; the chain verifies offline against TNIP-001 cached public keys. AgentCards gain an opt-in `capability_roots[]` array; ValidationRecords (TNIP-005) MAY include a `capability_proof` binding the work to its authorization chain; Memory ACLs (TNIP-009) accept UCAN URIs.

---

## 4. The reference implementation

A protocol without an implementation is a paper. A protocol with one implementation is a product. A protocol with two independent implementations is on track to be a standard. OAN launches with one reference implementation and is structured to make second and third implementations cheap.

### 4.1 Tenzro Network as full-stack reference

Tenzro Network is the full-stack reference implementation of OAN. It implements the full family natively — substrate (TNIP-001..006), composition (TNIP-007..011), and the identity tier (TNIP-012..022) — and provides the surrounding infrastructure that a working agent web needs:

- **Models.** Multi-modal inference (forecast, vision, text-embedding, segmentation, detection, audio ASR, video) served by a federated provider mesh, payable in TNZO, with reputation tracked across providers.
- **Nodes.** A decentralized validator and provider mesh with HotStuff-2 BFT consensus, post-quantum hybrid signatures (Ed25519+ML-DSA-65), and TEE-weighted leader selection.
- **Storage.** Tenzro Mesh — a content-addressed, erasure-coded storage substrate implementing TNIP-003 natively, with proof-of-storage challenges and TNZO-denominated payment.
- **Network orchestration.** libp2p gossipsub topics for blocks, transactions, consensus, models, inference, agent messages, mesh availability, and discover queries.
- **Payments.** AP2, x402, MPP, ACP, and direct wire-level TNZO settlement; on-chain escrow primitive; micropayment channels for per-token billing; cross-chain bridges for ETH/USDC/USDT/SOL/BTC settlement.
- **Runtimes.** A multi-VM runtime supporting Ethereum-compatible (EVM), Solana-compatible (SVM), and Canton/DAML execution; ERC-4337 v0.8 account abstraction; ERC-8004 identity, reputation, and validation registries as native precompiles.
- **Blockchain.** A purpose-built L1 settlement layer with EIP-1559 fee market, Block-STM parallel execution, and adaptive burn governance.

Tenzro is not the only valid implementation of OAN. Ethereum mainnet plus ERC-8004 plus a Walrus-backed Mesh layer plus a Perplexity-style Discover index plus a Federation protocol veneer is also a valid implementation. So is Solana plus a Filecoin-backed Mesh plus an Anthropic-Skills-derived Skills profile. The conformance test suite (`spec/conformance/`) is the arbiter; it tests behavior, not implementation.

A reference implementation exists for the same reason every successful standard has had one: a complete, opinionated, working system is the fastest way to make the spec real and to surface ambiguities that pure-paper review will miss. Tenzro Network is structurally not privileged in the spec text — `implementations/tenzro.md` is one entry in a list of implementations — but it is the implementation that demonstrates the spec works end-to-end today.

### 4.2 What independent implementations look like

The spec is designed so a competent team can implement any single layer in 4–8 weeks atop existing primitives:

- A Resolver implementation can be a 2,000-line Rust or Go service that resolves DIDs against `did:web`, `did:key`, and an allowlist of blockchain DID methods.
- A Skills implementation can be a JSON-Schema-validated parser and a runtime adapter that loads skills into MCP-compatible agent runtimes.
- A Mesh implementation can be a Walrus client wrapper that adds AttestationRequest / MeshReceipt veneer.
- A Discover implementation can be a vector index (Turbopuffer, LanceDB, Qdrant) with a thin OAN Discover query/response wrapper.
- A Validation implementation can be a coordination contract on any EVM-compatible chain that records `ValidationRecord` entries; the underlying TEE/ZK/optimistic/restaked verification is delegated to existing providers.
- A Federation implementation can be a 1,500-line service that mirrors MCP Registry and AGNTCY Agent Directory feeds into a local index.

The gap between "no implementation" and "two independent implementations" is on the order of months for a small team, not years for a foundation. That is the test that distinguishes a tractable specification from a wish-list.

### 4.3 Why this is not another centralized AI or compute network

The 2024–2026 landscape produced two adjacent species of system that OAN is sometimes confused with. The first is the single-vendor AI API — OpenAI, Anthropic, Google, xAI — where one provider runs the inference, sets the price, and gates access via API keys. The second is the hyperscaler-locked compute network — AWS Bedrock, Azure OpenAI, Vertex AI — where the vendor mediates discovery and the customer is bound to the substrate. Both are excellent products. Neither satisfies the five internet properties (§5).

OAN is structurally different along three axes:

- **Discovery is federated.** TNIP-004 Discover is a query/response interface, not a hosted directory. Anyone may operate a Discover endpoint; TNIP-006 Federation lets endpoints mirror each other. No party gatekeeps which agents are findable.
- **Compute is provider-mesh.** TNIP-008 Compute publishes provider cards that an agent can rank, route, and pay against. A request for inference resolves to a competitive pool of providers across operators, geographies, and hardware classes — not a single vendor's API.
- **Settlement is open.** TNZO is the protocol's unified settlement unit (§5.9). Any provider may earn TNZO by serving inference, hosting Mesh storage, validating work, or running a node. No vendor is the rentier of the network.

The test is reversibility. If an OAN-conformant agent built against Tenzro Network can be moved to an Ethereum-plus-Walrus-plus-Filecoin implementation with no spec change, OAN is doing its job. If it cannot, OAN has failed at being a standard.

---

## 5. How OAN satisfies the five internet properties

This section is the verification of the unique claim. For each property, the design choices that make it hold are listed. These are not aspirational; they are the MUSTs in §3.

### 5.1 Permissionless participation

- A DID can be issued under `did:tn:`, `did:web`, `did:key`, or any other registered DID method without registration with Tenzro Foundation or any other party.
- An AgentCard can be published at any HTTPS URL or any DID-method-defined location; resolution does not require approval.
- A Mesh storage node may join the network by publishing a MeshNodeCard; no allowlist.
- A Discover index may be operated by anyone; no canonical index.
- A Validation record may be issued by any verifier whose mode is recognized by the spec; no allowlist of verifiers.
- A Federation participant may pull and push to any other Federation participant whose policy permits it; no central registry.

### 5.2 Federated economics

- Every AgentCard advertises payment endpoints; an agent that can be discovered is an agent that can be paid.
- Every Mesh receipt embeds a payment proof; storage is paid wire-to-wire, not invoiced.
- Every Discover result carries pricing; cost is queryable as a structured field.
- Every ValidationRecord carries a settlement leg; verification has an economic settlement, not a reputation gesture.
- Payment protocols (AP2, x402, MPP, ACP) are referenced normatively; OAN adds a wire-level payment endpoint declaration but does not invent its own payment protocol.

### 5.3 Multi-vendor by construction

- All wire formats are vendor-neutral. `did:tn:`, `tn/*` gossip topics, `/.well-known/tn/agent-card.json`, `*.skill.toml`, `MeshReceipt`, `DiscoverResult`, `ValidationRecord`, `RegistryManifest` — none carry a vendor name.
- The conformance test suite (`spec/conformance/`) tests behavior, not implementation. Any team that passes conformance is an implementation; no implementation is structurally privileged.
- Adapter resolution is mandatory: a Resolver MUST handle non-`did:tn:` DIDs. The wire is the point of integration; an Ethereum agent and a Tenzro agent and a plain-DNS agent are all reachable from the same Resolver call.

### 5.4 End-to-end principle

- The substrate provides exactly six things and nothing else: names, skills, hosting, discovery, validation, federation.
- Application semantics — what an agent does, what model it calls, what tool it invokes, what workflow it orchestrates — live at the edges. The spec does not specify what an agent does; it specifies how an agent is named, found, hosted, paid, and verified.
- Transport (MCP, A2A) is referenced, not redefined. The substrate carries the transport envelope; it does not interpret the transport payload.

### 5.5 Survival without any single operator

- Stewardship is migrateable. `GOVERNANCE.md` contemplates migration of stewardship to the Linux Foundation Agentic AI Foundation once three independent implementations are in production and the first specification (TNIP-001) reaches Stable status. No vendor capture of governance.
- The reference implementation is replaceable. Tenzro is the most complete implementation today; a competent team can build a competing implementation by stitching existing primitives. The conformance test suite is the arbiter.
- No protocol-level dependency on any single chain. Validation can run on Ethereum mainnet; Mesh can run atop Walrus or Filecoin; Resolver can run over plain DNS-AID; Discover can be a Turbopuffer index. Tenzro happens to provide all six in one substrate; this is convenient, not required.
- Apache-2.0 throughout. No relicensing without unanimous editor approval and a 90-day public comment window. The IETF Trust Note Well IPR model permits later promotion to an IETF or W3C track without IPR re-litigation.

The claim is verifiable, not aspirational. The MUSTs in §3 are the verification harness.

### 5.6 Accountability and transparency by construction

The agent web inherits a property the human web never had: every actor has a cryptographic identity. TNIP-001 makes the AgentCard the resolution root; TNIP-012 carries the guardian-agent hierarchy that anchors autonomous agents to verifiable real-world principals; TNIP-013 records delegation scopes (per-transaction caps, per-day caps, allowed operations, allowed counterparties, time bounds). Four properties follow:

1. **Every action is signed.** A request, a payment, a Mesh receipt, an inference result all carry a signature that resolves through TNIP-001 to a public key. Repudiation is not possible after the fact.
2. **Every autonomous agent has a guardian.** TNIP-012 distinguishes human identities, delegated agents (controller_did set to a human's DID), and autonomous agents (controller_did set to another machine's DID). The chain terminates at a human or a system DID; "no one is accountable" is not a valid state.
3. **Every consequential operation is on-chain or in a signed log.** Identity registration, delegation grant, validation request, settlement, dispute, and revocation all land in a public registry (TNIP-005 Validation, TNIP-013 Delegation, the chain-binding specs TNIP-017..022).
4. **Revocation is cascading.** Per TNIP-012/013, revoking a guardian identity revokes every agent it controls; revoking an agent identity revokes every credential and delegation rooted at it. Compromise has a defined containment story.

These are not policy promises. They are protocol invariants: an implementation that omits any of them fails the conformance suite for the spec that mandates it.

### 5.7 AI safety as protocol property

Most AI safety frameworks (NIST AI RMF, EU AI Act Article 14, OWASP LLM Top 10, OWASP Agentic Top 10) are written as expectations on AI developers and operators. OAN treats a subset of them as protocol-level invariants enforced at the wire:

- **Excessive agency (OWASP Agentic A1).** TNIP-013 Delegation caps an agent's authority at the delegation grant; TNIP-011 Auth attenuates capability chains so no successor may broaden a predecessor's scope. An agent that attempts to act beyond its scope is rejected at the validator, not at audit time.
- **Goal manipulation / prompt injection (Agentic A2, LLM A1).** TNIP-005 Validation produces ValidationRecords that bind an agent's *work* (input, output, model, parameters) to its *authorization chain* via the TNIP-011 capability proof. A run produced under a manipulated prompt is detectable post-hoc by inspecting the chain.
- **Identity spoofing (Agentic A3).** TNIP-001 resolution requires a DID-bound signature on every AgentCard; TNIP-012 binds machine identities to a guardian; TNIP-007 Handles use SVCB-anchored DNS records so a human-readable name cannot be silently rebound.
- **Memory tampering (Agentic A6).** TNIP-009 Memory records carry signatures and TNIP-005 ValidationRecords; agent-memory archived to TNIP-003 Mesh is content-addressed (BLAKE3 + SHA-256) so tampering is detectable end-to-end.
- **Insecure output handling (LLM A2).** TNIP-005 Validation supports TEE attestation, ZK proofs, optimistic challenges, and restaked attestation — relying parties can demand the level of assurance proportional to the consequence of trusting the output.
- **Sensitive information disclosure (LLM A6).** TNIP-010 Credentials profile selective-disclosure (SD-JWT VC, BBS+) so an agent can prove `over_18 == true` without disclosing the date of birth, prove `kyc_tier ≥ Enhanced` without disclosing the document.

Safety properties that depend on model behavior remain the implementer's responsibility. Safety properties that depend on protocol behavior are enforced by the protocol.

### 5.8 Enforceability vs policy-as-PDF

NIST AI RMF, the EU AI Act, ISO/IEC 42001, the OWASP catalogs, and most enterprise AI policies share a structural property: they describe what *should* be true, then rely on audit, attestation, and litigation to detect when it is not. The control surface is human review of after-the-fact evidence.

OAN inverts this where the protocol can. Spending caps in TNIP-013 are enforced at the signing step inside the validator module (ERC-7579 in the reference implementation), not by reading a policy document. Capability attenuation in TNIP-011 is enforced by the verifier walking the UCAN chain, not by a reviewer reading a delegation memo. Validation requirements in TNIP-005 are enforced by the relying party demanding a ValidationRecord at request time, not by an auditor checking logs months later. Revocation in TNIP-012 cascades through the registry the moment the guardian signs the revocation, not when the next audit runs.

The result is not that policy-as-PDF goes away — regulatory frameworks remain, and OAN agents must comply with the jurisdictions they operate in. The result is that the *enforcement surface* shifts from "humans review records after the harm" to "the protocol refuses the action before it happens." That is the same shift TLS made for confidentiality on the web: not "policy says don't sniff," but "the wire format makes sniffing useless."

### 5.9 TNZO as unified settlement; secondary protocols as interop layers

The reference implementation (§4.1) uses TNZO as a single settlement unit. The same token pays for gas on the L1, for AI inference, for TEE compute, for Mesh storage, for skill execution, for task assignment, for validator stake, for protocol governance — a property that follows directly from making the AgentCard payment-aware (§2.1). Humans pay in TNZO; agents pay in TNZO; the protocol does not distinguish.

The secondary payment protocols OAN profiles — AP2, x402, MPP, ACP — are interoperability layers, not replacements:

- **AP2 (Google).** Intent + Cart + Payment mandate flow. OAN maps the cart mandate to TNIP-013 spending policy enforcement; the reference implementation requires HITL approval at the cart-confirmation step for any cart that exceeds the delegation's per-transaction cap.
- **x402 (Coinbase).** HTTP 402 challenge / EIP-3009 transferWithAuthorization. OAN treats the 402 challenge as a substitutable wrapper over the native TNZO settlement path — relying parties may demand x402 specifically when settling on an external chain.
- **MPP (Stripe + Tempo).** Session-based streaming payments with HTTP 402. OAN profiles MPP for long-lived agent-to-agent sessions (e.g. an inference stream); session lifecycle, credential rotation, and HITL escalation are wired through TNIP-011 capability tokens.
- **ACP (Visa Tap to Pay for AI Agents, Mastercard Agent Pay, L402, RFC 9421).** Card-network rails extended to agents. OAN profiles ACP so that an agent holding a card credential can settle in fiat against legacy merchants — the agent's authorization chain is captured in TNIP-013, and HITL approval is required for any transaction above the delegation cap.

Every secondary protocol has HITL escalation hooks. The protocol does not assume autonomous spend at any tier; it assumes *defined* spend — autonomous within the bounds set by the human, escalating to the human when the bounds are exceeded. TNZO is the substrate; AP2/x402/MPP/ACP are how the substrate reaches the rest of the world.

---

## 6. Why now

Three forces have converged in 2025–2026 that make OAN shippable now in a way it would not have been even twelve months earlier.

**Transport is settled.** MCP and A2A have been donated to neutral foundations and are being implemented by every major agent vendor. The transport question — "how does an agent talk to a tool, and how does an agent talk to another agent" — is no longer the bottleneck. It is a stable substrate to build on.

**Identity has a public-chain anchor.** ERC-8004 went live on Ethereum mainnet on 2026-01-29. Identity, reputation, and validation are now first-class on a public, permissionless ledger. OAN Validation references ERC-8004 directly; an OAN implementation may use ERC-8004 as its validation substrate.

**Decentralized storage is production-ready.** Walrus shipped on Sui mainnet on 2025-03-25 with Red Stuff erasure coding. Filecoin PDP is live. Arweave + AO is live. Codex is in late-stage testnet. The storage layer for an agent-native web exists; OAN Mesh is a veneer over these primitives, not a from-scratch storage build.

**Payments have multiple converging proposals.** AP2 (Google), x402 (Coinbase), MPP (Stripe + Tempo), ACP (Visa Tap, Mastercard Agent Pay, L402, RFC 9421). The wire-level "agents pay agents" question has at least four serious answers, and each is already shipping. OAN does not need to invent a payment protocol; it needs to wire one (or all) into AgentCard.

**Standards bodies are receptive.** The Linux Foundation Agentic AI Foundation formed in 2025-12-09 with 170+ organizations. The IETF DNSOP working group has three competing agent-DNS drafts on its agenda. The W3C Community Group process is functioning. The path from "draft on GitHub" to "I-D" to "RFC" is open in 2026 in a way it has not been for prior agent-web efforts.

The 2026 window is real and finite. A protocol family that ships specs, conformance tests, and a working reference implementation in 2026 has a chance to be the standard. A protocol family that takes until 2028 will arrive after Microsoft, Google, Cisco, or the LF AAIF has shipped a comparable umbrella under their own governance. OAN exists to ship in the window.

---

## 7. Governance

The Open Agent Network is stewarded by Tenzro Foundation, a non-profit. The Foundation is the coordinating body, not the authority. Specifications are advanced by editor consensus, not by Foundation fiat. The full governance model is in `GOVERNANCE.md`; the summary:

- **Editors** are individuals (not organizations) who maintain specific specifications. Editors recuse on changes that materially advantage a single implementation they represent.
- **Implementers** are organizations or individuals shipping conformant implementations. Implementers carry consultative weight in spec discussions proportional to deployment scale and conformance coverage.
- **Contributors** are anyone who files an issue, opens a PR, or participates in discussion. No formal status required.
- **Decisions.** Editorial changes (typo fixes, clarifications) merge with one editor approval and a 7-day silent window. Substantive changes require 14-day public comment, at least one implementer commitment, and consensus of editors of the affected spec. New specifications require 30-day public review.
- **IPR.** OAN follows the IETF Trust Note Well model. Contributions are submitted under Apache-2.0; no royalty-bearing patent claims are accepted.
- **No tokens.** The standards family is permissive open source. Foundation funding comes from membership dues, sponsorships, and donations, not from token issuance. There is no standards-family token. There is no Foundation token.
- **Foundation track.** The intention is to migrate stewardship to a neutral foundation (likely the LF AAIF, alongside MCP and A2A) once three independent implementations are in production, TNIP-001 is Stable, and an IETF I-D has been published. Migration is a one-way move.

Governance is not the protocol. The protocol is the wire. Governance is the process for evolving the wire. The spec text is intentionally short on governance specifics because the test of whether the protocol is healthy is the test of whether the wire-level invariants hold across implementations, not whether the governance process feels procedurally legitimate.

---

## 8. Risks and limitations

The spec is honest about what it is and is not.

**Risk: another umbrella ships first.** Microsoft (Open Agent Network framing at Build 2025), Cisco (AGNTCY with 75+ companies), Google (A2A + AP2), Anthropic (MCP + Skills), or the LF AAIF directly could ship a comparable umbrella spec covering all six layers under their own governance. The mitigation is to ship fast and ship neutral — the spec text and the conformance suite are the artifacts that distinguish OAN from a vendor-led umbrella, and they need to land in 2026.

**Risk: insufficient implementation diversity.** A spec with one implementation is a product. The MUSTs in TNIP-002 and TNIP-006 require two independent implementations before promotion to Proposed status. If the second implementation does not materialize, OAN remains Draft and the claim of "internet-class" is not verified.

**Risk: payments fragmentation.** The payments layer is referenced but not chosen. AP2, x402, MPP, ACP, and direct wire-level settlement are all valid. If the payments space does not converge, OAN agents end up needing to implement multiple payment endpoints to be reachable by all clients. The mitigation is the payments-endpoint declaration on AgentCard: an agent declares what it accepts, and a client picks. Fragmentation at the payments layer is tolerable; fragmentation at the discovery layer is not.

**Risk: regulatory friction.** Payments, KYC, agent autonomy, and TEE attestation are all under active regulatory scrutiny in 2026. OAN is a specification, not a product, and avoids regulatory exposure by construction (no token, no central treasury, no operator). Implementations are responsible for their own regulatory posture; the spec does not impose KYC or geographic restrictions.

**Risk: no production usage at launch.** OAN launches as Draft. The conformance test suite, the reference implementation, the IETF drafts, and the foundation-track plan exist; production deployments at scale do not yet. The spec is honest about this; the value proposition is the architecture, not yet the user count.

**Limitation: substrate is minimal.** OAN does not specify model formats, agent runtimes, prompt formats, or workflow languages. These are the application layer. A protocol that tries to specify them ceases to be a protocol and becomes a platform. The choice to keep the substrate minimal is deliberate.

**Limitation: no consensus on TEE / ZK / optimistic / restaked supremacy.** OAN Validation accepts all four modes and does not pick a winner. This is correct (different work products warrant different modes) but it is also a place where future spec evolution may need to add normative guidance ("for inference work products of payload class *X*, mode *Y* is RECOMMENDED").

---

## 9. Path to first deployment

The trajectory from this paper to working deployments is concrete.

**Q2 2026.** Foundation standards repository public. The substrate (TNIP-001..006), composition (TNIP-007..011), and identity (TNIP-012..022) tiers published as Draft. Reference implementation (Tenzro Network) covers the substrate end-to-end and the composition and identity tiers via TDIP, Agent Kit, the intelligence marketplace, and the chain-specific bindings. Conformance test suite for TNIP-001 (Resolver) and TNIP-002 (Skills) published.

**Q3 2026.** Second independent implementation (target: Ethereum + ERC-8004 + Walrus) covers TNIP-001, TNIP-002, TNIP-005, and TNIP-020 (EVM Binding). IETF I-D published for TNIP-001 (DNSOP working group) and TNIP-003 (TBD working group). W3C Community Group convened.

**Q4 2026.** Conformance test suite for the substrate. TNIP-001 advances from Draft to Proposed (two independent implementations, conformance evidence). TNIP-002 and TNIP-005 advance to Proposed. First conformance vectors for the identity tier published.

**2027.** First specifications advance to Stable. Foundation-track migration to LF AAIF when criteria met (three independent implementations in production, TNIP-001 Stable, IETF I-D published).

These dates are intentions, not promises. The spec advances on adoption evidence, not calendar.

---

## 10. Closing

Every successful internet protocol of the last forty years has followed the same arc: a single team builds a tightly coupled implementation, dominates a window, then donates the spec to a neutral body once it has won. HTTP went from CERN to W3C/IETF. MCP went from Anthropic to the LF AAIF. A2A went from Google to the Linux Foundation. ERC-8004 went from a single EIP to a mainnet primitive in less than a year.

OAN makes a different bet: the neutrality is built in from day one, the reference implementation does not own the spec, and the donation arc is contemplated in the founding governance document. The bet is that 2026 is late enough in the agentic-web timeline that adopters will pay a small premium for neutrality at launch — and that the first protocol family to credibly offer it will accumulate the implementations that make it the standard.

The web of 1995 did not ask permission. Neither will the agent web.

---

## Appendix A: Glossary

- **OAN.** Open Agent Network. The protocol family this paper describes.
- **Tenzro Foundation.** The non-profit that stewards OAN and the Tenzro Network reference implementation.
- **AgentCard.** A signed JSON document advertising an agent's DID, public keys, transports, payment endpoints, skills, mesh pointers, and validation references. Resolved via TNIP-001.
- **MeshReceipt.** A signed receipt from a Mesh storage node binding a content hash to a storage commitment. Defined in TNIP-003.
- **DiscoverResult.** A signed search result from a Discover index. Defined in TNIP-004.
- **ValidationRecord.** A signed attestation that a unit of agent work was verified under a specific mode (TEE / ZK / optimistic / restaked). Defined in TNIP-005.
- **RegistryManifest.** A registry's published manifest declaring its corpus root, update feed, and mirror policy. Defined in TNIP-006.
- **DID.** Decentralized Identifier per the W3C DID Core data model. OAN uses `did:tn:` as its preferred method but resolves any registered DID method.
- **MCP.** Model Context Protocol. Transport between an agent and its tools.
- **A2A.** Agent-to-Agent. Transport between agents.
- **TEE.** Trusted Execution Environment. Hardware-attested isolated execution (Intel TDX, AMD SEV-SNP, AWS Nitro, NVIDIA confidential computing).
- **ZK.** Zero-knowledge. A cryptographic proof of a computation's correctness without revealing inputs.
- **Optimistic verification.** Verification by challenge window (Arbitrum BoLD model).
- **Restaked verification.** Verification by a quorum of operators bonded by restaking (EigenLayer AVS model).

## Appendix B: Specifications index

**Substrate**

| ID | Title | Status |
|---|---|---|
| TNIP-001 | Resolver — Agent-DNS, DID resolution | Draft |
| TNIP-002 | Skills — portable procedural memory | Draft |
| TNIP-003 | Mesh — decentralized hosting | Draft |
| TNIP-004 | Discover — conversational discovery | Draft |
| TNIP-005 | Validation — verifiable agent work | Draft |
| TNIP-006 | Federation — cross-registry mirror | Draft |

**Composition**

| ID | Title | Status |
|---|---|---|
| TNIP-007 | Handles — human-readable agent names | Draft |
| TNIP-008 | Compute — provider cards for inference | Draft |
| TNIP-009 | Memory — typed agent memory | Draft |
| TNIP-010 | Credentials — selective disclosure profile | Draft |
| TNIP-011 | Auth — delegated authority (UCAN 1.0 profile) | Draft |

**Identity**

| ID | Title | Status |
|---|---|---|
| TNIP-012 | Identity — guardian/agent hierarchy, KYC tiers, MPC custody | Draft |
| TNIP-013 | Delegation — spending policies, HITL approval, lifecycle controls | Draft |
| TNIP-014 | Knowledge — knowledge graph and social intelligence layer | Draft |
| TNIP-015 | Marketplace — intelligence marketplace protocol | Draft |
| TNIP-016 | Consensus — agent coordination and multi-agent consensus | Draft |
| TNIP-017 | Tenzro Binding — Tenzro Network identity + verification layer | Draft |
| TNIP-018 | Tempo Binding — Tempo Network payment layer (TIP-20 USDC, MPP) | Draft |
| TNIP-019 | Canton Binding — Canton Network private settlement (DAML) | Draft |
| TNIP-020 | EVM Binding — ERC-8004 NFT identity registry on EVM chains | Draft |
| TNIP-021 | Solana Binding — R8004 Token-2022 soulbound identity on Solana | Draft |
| TNIP-022 | x402 Binding — x402 micropayment protocol binding | Draft |

## Appendix C: References

Normative references are listed in each individual specification. The informative references for this paper:

- Berners-Lee, T. *Information Management: A Proposal.* CERN, 1989.
- Saltzer, J., Reed, D., Clark, D. *End-to-End Arguments in System Design.* ACM TOCS, 1984.
- W3C DID Working Group. *Decentralized Identifiers (DIDs) v1.0.* W3C Recommendation, 2022.
- IETF DNSOP. Drafts: ANS (OWASP), DNS-AID (Infoblox), AgentDNS (China Telecom). 2026.
- Anthropic. *Model Context Protocol Specification.* 2024–2025; donated to Linux Foundation Agentic AI Foundation, Q4 2025.
- Google. *Agent-to-Agent Protocol.* 2025; donated to Linux Foundation, June 2025.
- Ethereum. *ERC-8004: Trustless Agents — Identity, Reputation, Validation.* Ethereum mainnet 2026-01-29.
- Mysten Labs. *Walrus: Decentralized Blob Storage with Red Stuff Erasure Coding.* Sui mainnet 2025-03-25.
- Filecoin. *Proof-of-Data-Possession (PDP).*
- IETF. *RFC 9460: Service Binding and Parameter Specification via the DNS (SVCB and HTTPS Resource Records).*
- IETF. *RFC 8174 / RFC 2119: Key words for use in RFCs.*
