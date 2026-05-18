# TNIP-009: OAN Memory

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Memory specifies a wire-level descriptor for agent memory: episodic, semantic, procedural, and scratchpad. A `MemoryRecord` references content-addressed memory blobs (durable through TNIP-003 Mesh, optionally encrypted), declares the memory's type, scope, retention, and access controls, and binds the record to a controlling DID. A `MemoryIndexCard` describes a vector or hybrid index over a set of memory records. The spec does not pick a vector database, an embedding model, or a memory-architecture framework (Letta, MemGPT, mem0, Zep, etc.); ProviderCards (per TNIP-008) and AgentCards (per TNIP-001) MAY reference Memory records and indexes via stable URIs. The result: agent memory becomes portable across runtimes; a user-owned memory store survives provider rotation and inter-operates across agent ecosystems.

## 3. Motivation

Long-running agents need memory. The state-of-the-practice in 2026 splits memory into four kinds, each with different read/write/retention semantics:

- **Episodic.** "What happened in past interactions." Time-indexed conversation traces, tool-use logs, decision history. Letta, Zep, mem0 emphasize this.
- **Semantic.** "What I know." Distilled facts, relationships, embeddings of reference material. Vector databases (Turbopuffer, LanceDB, Qdrant, Weaviate) plus document stores.
- **Procedural.** "Skills I have learned." Stable how-to knowledge that may evolve. TNIP-002 Skills covers this when published as a manifest; in-place procedural memory is more fluid.
- **Scratchpad.** "Working notes for the current task." Short-lived, often per-conversation, often structured (planning trees, ReAct traces).

No agent web specification today defines a wire format for any of these. AgentCards (TNIP-001) reference no memory. Skills (TNIP-002) cover procedural-as-published but not procedural-as-evolving. Mesh (TNIP-003) provides durable storage but no memory typing or access semantics.

Without a memory primitive: a user's chat history with one runtime cannot move to another; a user's preferences and facts have to be re-learned on every provider switch; provider lock-in is the default. This is the agent-web equivalent of email refusing to let you export your inbox.

OAN Memory specifies the wire format only. It defers ranking, summarization, forgetting, conflict resolution, and embedding choice to implementations.

## 4. Specification

### 4.1 The MemoryRecord

A `MemoryRecord` describes one memory item:

| Field | Required | Description |
|---|---|---|
| `record_id` | MUST | Globally unique. RECOMMENDED: SHA-256 over canonical content. |
| `controller_did` | MUST | DID that controls read/write authority. Often the user, may be the agent. |
| `agent_did` | MAY | DID of the agent the memory is associated with. Absent for user-owned cross-agent memory. |
| `kind` | MUST | One of `episodic`, `semantic`, `procedural`, `scratchpad`. |
| `scope` | MUST | One of `private`, `shared`, `public`. |
| `created_at` | MUST | ISO 8601 UTC. |
| `expires_at` | MAY | ISO 8601 UTC. Absent means indefinite. |
| `retention_policy` | MAY | One of `keep`, `summarize-then-discard`, `decay`, `redact-after`. |
| `body_ref` | MUST | Content-addressed reference to the memory body (Mesh CID per TNIP-003, or `data:` URI for inline small payloads). |
| `body_size_bytes` | SHOULD | Size of the dereferenced body. |
| `body_hash` | MUST | Content hash; multibase-encoded SHA-256 or BLAKE3. MUST match the dereferenced `body_ref`. |
| `body_encryption` | MAY | If encrypted, descriptor of the cryptosuite (e.g., `XChaCha20-Poly1305`) and key reference. |
| `tags` | MAY | Array of free-form labels for indexing. |
| `embeddings` | MAY | Array of `EmbeddingPointer` objects (§4.3). |
| `links` | MAY | Array of references to other MemoryRecords (`{rel, record_id}`). |
| `provenance` | MAY | Pointer to the TNIP-005 ValidationRecord(s) that produced this memory. |
| `signature` | MUST | Detached signature by `controller_did`, JCS-canonicalized. |

### 4.2 Scope semantics

| Scope | Read access | Write access |
|---|---|---|
| `private` | `controller_did` only | `controller_did` only |
| `shared` | Per `acl[]` field | Per `acl[]` field |
| `public` | Anyone | `controller_did` only |

When `scope=shared`, the record MUST carry an `acl[]` array of `{did, capabilities}` entries. The capability strings are normatively `read`, `write`, `delegate`, with extension via `x-`. The `delegate` capability allows further onward sharing per TNIP-011 (Auth, draft).

When `scope=private`, the body SHOULD be encrypted. `body_encryption` declares the suite; key wrapping for the controller is implementation-defined (but see TNIP-011).

### 4.3 EmbeddingPointer

A `MemoryRecord` MAY carry pointers to embeddings stored in a vector index:

| Sub-field | Required | Description |
|---|---|---|
| `index_id` | MUST | Identifier of the MemoryIndex (§4.4). |
| `embedding_model` | MUST | Stable identifier (e.g., `qwen3-embedding-4b`, `embedding-gemma-300m@matryoshka:512`). |
| `dim` | MUST | Vector dimension (post-truncation if Matryoshka). |
| `vector_id` | MUST | Identifier of the vector within the index. |
| `space` | MAY | Distance metric: one of `cosine`, `dot`, `l2`. Default `cosine`. |

A single record MAY carry multiple embeddings (different models, different dims) so cross-model retrieval is possible.

### 4.4 The MemoryIndexCard

A memory-index operator publishes a `MemoryIndexCard`:

| Field | Required | Description |
|---|---|---|
| `did` | MUST | Index operator DID. |
| `version` | MUST | Card version. |
| `query_endpoint` | MUST | HTTPS endpoint for vector / hybrid queries. |
| `embedding_models` | MUST | Models the index has embedded under (with dims). |
| `kinds_indexed` | MUST | Subset of `episodic / semantic / procedural / scratchpad`. |
| `controllers_indexed` | MUST | Either `["*"]` (open index) or an explicit list of controller DIDs whose records are indexed. |
| `inclusion_criteria` | MUST | Documented inclusion rules. |
| `pricing` | MAY | Per-query pricing schedule. |
| `payment_endpoints` | MAY | Reuses AgentCard format. |
| `signature` | MUST | Detached signature. |

The schema is at `spec/wire/memory-index-card.schema.json`. The query/response formats reuse the TNIP-004 patterns (`spec/wire/discover-query.schema.json` for queries, with `filters.memory` block for memory-specific filters; an analogous `memory-response.schema.json` returns ranked `MemoryRecord` references).

### 4.5 Composition with TNIP-001 (Resolver)

An `AgentCard` MAY reference an agent's memory entry-points via a new optional field `memory[]`:

```json
"memory": [
  {
    "kind": "episodic",
    "index_uri": "https://memory.example/.well-known/tn/memory-index-card.json",
    "controller_did": "did:tn:user-...",
    "scope_hint": "shared"
  },
  {
    "kind": "semantic",
    "index_uri": "https://memory.example/.well-known/tn/memory-index-card.json#semantic"
  }
]
```

`memory[]` is advisory; the authoritative source is the MemoryIndexCard at the referenced URI. This field is non-breaking; existing AgentCards without `memory[]` remain conformant.

### 4.6 Composition with TNIP-003 (Mesh)

Memory bodies SHOULD be stored on OAN Mesh via TNIP-003. The `body_ref` of a MemoryRecord points to a Mesh CID; the MeshReceipt provides durable-storage attestation. Mesh tombstoning supports the retention policies in §4.1 and the subject-redaction verb (per `gap-analysis-2026-05` M3).

### 4.7 Composition with TNIP-005 (Validation)

A MemoryRecord's `provenance` field MAY point to ValidationRecords that produced it (e.g., a semantic fact distilled from inference, with the TNIP-008 ProviderCard, model hash, and ZK proof on chain). This provides cryptographic provenance for memory content — a critical primitive for regulated deployments.

### 4.8 Composition with TNIP-006 (Federation)

Memory indexes MAY federate via TNIP-006. A `MemoryIndexCard` is a federable `entry_kind=memory_index_card` (extension of TNIP-006's `entry_kinds`). This lets a user publish a memory index and have it mirrored across multiple discovery surfaces without operator buy-in.

The `MemoryRecord` itself federates only when `scope=public`. `private` and `shared` records MUST NOT be mirrored across TNIP-006 — they are user-controlled and authoritative at the controller's chosen storage location.

### 4.9 Forgetting / right to be forgotten

Memory deletion is normatively supported in two paths:

1. **Controller-initiated.** The controller signs a `MemoryRevocation` (extending the TNIP-006 FeedEntry `op=remove` with `revocation_evidence.initiator=publisher`). Receivers MUST tombstone.
2. **Subject-initiated (data-subject-initiated).** A data subject (whose personal data is recorded) signs a `MemoryRedaction` per the same envelope with `initiator=subject`. Receivers MUST honor even if the controller disagrees. This is the GDPR Art.17 / EU AI Act Art.10 compliance path established in `gap-analysis-2026-05` M3.

A `retention_policy=summarize-then-discard` MAY be implemented client-side: the controller writes a summary record, deletes the original. The summary record MAY carry an `extensions.summarized_from` pointer to the original body hash for audit.

### 4.10 Vendor neutrality (normative)

A MemoryRecord MUST NOT mandate a vendor-specific embedding model, vector database, encryption suite, or framework. Field values are open enumerations.

A MemoryIndexCard MUST publish complete inclusion criteria. Opaque indexes are non-conformant.

A user-controlled memory store MUST be portable: a user MAY export all their MemoryRecords (with bodies) as a single archive and re-import to a different runtime. The archive format is described in §5.

The protocol does not operate a canonical memory index. Multiple parallel indexes coexist by design.

## 5. Wire format

Schemas at:
- `spec/wire/memory-record.schema.json`
- `spec/wire/memory-index-card.schema.json`

Portable archive format (informative): a `.tar` archive containing `manifest.json` (an array of MemoryRecord objects with their body hashes) plus a `bodies/` directory of content-addressed body files. The manifest is JCS-canonicalized and signed by the controller DID.

## 6. Security considerations

**Memory poisoning.** An adversary writes false memories to manipulate future agent decisions. Mitigation: every MemoryRecord is signed by `controller_did`; agents SHOULD treat memories with weak provenance differently from validated facts. The `provenance` field provides audit-grade lineage.

**Memory exfiltration.** A compromised agent leaks private memories. Mitigation: `scope=private` records SHOULD be encrypted at rest; the controller's key is the only decryption authority. The agent receives decrypted memory only when authorized per TNIP-011.

**Cross-tenant leakage in shared indexes.** A vector index serving multiple controllers leaks via similarity queries. Mitigation: indexes SHOULD partition by `controller_did` at the storage layer; a query MUST be scoped to authorized partitions only. `controllers_indexed` declares the partitioning posture.

**Inference attacks via embeddings.** Embedding inversion can recover original text from vectors. Mitigation: high-sensitivity records SHOULD use noise-augmented embeddings or refuse to expose embeddings publicly. The `embeddings[]` array is OPTIONAL.

**Memory-driven prompt injection.** A retrieved memory contains adversarial instructions that hijack the agent. Mitigation: out of scope at the protocol layer; the runtime is responsible for instruction-context isolation. The protocol provides provenance so the runtime can apply trust-tier policies.

**Replay of forgotten memory.** A revoked record persists in mirror caches. Mitigation: §4.9 redaction propagates through TNIP-006; clients SHOULD periodically re-sync from authoritative sources.

**Malicious retention policy.** A `retention_policy=keep` record overstays a regulatory horizon. Mitigation: regulated deployments SHOULD set explicit `expires_at`; the runtime SHOULD enforce expiration.

**Linkability across agents via shared memory.** A user-owned semantic memory shared across two agents allows correlation. Mitigation: the user controls scope; per-agent memory partitions via separate `controller_did` keys give per-agent unlinkability.

**Encryption-key loss.** A lost controller key renders private memories unrecoverable. Mitigation: out of scope; key recovery is an TNIP-011 / wallet-layer concern.

## 7. Implementation notes

A minimum-viable memory store is ~800 lines:

- A storage backend (any KV store + object store, or a Mesh node).
- A vector index (Turbopuffer, LanceDB, Qdrant, Weaviate, pgvector, sqlite-vec).
- A signing path (Ed25519).
- A query endpoint that accepts text + filter and returns ranked records.
- A federation hook for TNIP-006 (publishing a feed of MemoryIndexCard updates).

For embedding model choice, the spec is silent. Common 2026 defaults include Qwen3-Embedding 4B or EmbeddingGemma 300M with Matryoshka truncation; the index card declares what was used.

For frameworks: Letta and mem0 already implement episodic+semantic memory architectures; producing a MemoryRecord/MemoryIndexCard from their internal state is a serialization adapter. Zep and the LangChain memory abstraction can similarly be wrapped.

For retention policies, `summarize-then-discard` is the most compute-heavy: it requires running a summarization pass before deletion. Implementations MAY batch summarization to reduce overhead.

For the portable archive, exporting a multi-GB memory store as a single tar is impractical for very large memories; implementations MAY split into multipart archives with a top-level manifest.

The reference Tenzro implementation uses Mesh for body storage and a per-controller vector index. A federated cross-controller semantic-memory directory for `scope=public` records MAY be operated by any indexer; this is a non-trivial differentiator (the agent web's first federated public-knowledge memory) and a natural extension for any Discover index operator.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174.*
- IETF. *RFC 8785: JSON Canonicalization Scheme.*
- TNIP-001 OAN Resolver.
- TNIP-003 OAN Mesh.
- TNIP-005 OAN Validation.
- TNIP-006 OAN Federation.

### 8.2 Informative

- Letta. *Memory architecture for stateful agents.*
- MemGPT. *Operating systems for LLMs.*
- mem0. *Long-term memory for AI agents.*
- Zep. *Conversational memory layer.*
- LangChain. *Memory abstractions.*
- Turbopuffer, LanceDB, Qdrant, Weaviate, Pinecone, Milvus. *Vector databases.*
- pgvector, sqlite-vec. *Embedded vector indexes.*
- Qwen3-Embedding, EmbeddingGemma, BGE, GTE. *Embedding models.*
- IETF. *RFC 8439: ChaCha20 and Poly1305 for IETF Protocols.*
- W3C. *Verifiable Credentials Data Model 2.0.* (For provenance composition.)
- EU. *General Data Protection Regulation (Regulation 2016/679).*
- EU. *AI Act (Regulation 2024/1689).*
