# TNIP-004: OAN Discover

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Discover specifies a conversational discovery protocol for the agent web. A query is a natural-language string plus optional structured filters (skill category, payment requirement, license, validation requirement, modality, region). A response is a ranked list of `DiscoverResult` objects each carrying a DID, an excerpt, a citation set, a pricing summary, a validation summary, and the index operator's signature. Indices are publishable; any node MAY operate one. Verifiable indices commit their corpus root as a Merkle root and serve responses with Merkle proofs. Discover does not mandate a single canonical index; OAN does not operate one.

## 3. Motivation

The agent web needs search. Perplexity, Exa, and You.com demonstrate that conversational, citation-grounded retrieval is the right interface for agentic content. All of them are centralized. None are agent-native — they index web pages and PDFs, not AgentCards, skill manifests, or Mesh blobs. MCP Registry, AGNTCY Agent Directory, Smithery, Glama, and PulseMCP each maintain partial indices of the agent web; none federate normatively, none speak natural language at the query interface, none verify their results.

OAN Discover specifies the query/response protocol. It does not specify how an index ranks; ranking is the index operator's product. It does specify the wire format so that any index that conforms can be queried by any agent runtime.

## 4. Specification

### 4.1 The DiscoverIndexCard

A Discover index publishes an `IndexCard`:

| Field | Required | Description |
|---|---|---|
| `did` | MUST | Index operator DID. |
| `version` | MUST | Card version. |
| `query_endpoint` | MUST | HTTPS endpoint for queries. |
| `corpus_root` | MUST | Current Merkle root over the indexed corpus. |
| `corpus_size` | MUST | Number of entries. |
| `last_updated` | MUST | ISO 8601 UTC of last corpus update. |
| `inclusion_criteria` | MUST | Documented rules: what is indexed, on what schedule, with what filtering. |
| `supported_filters` | MUST | List of structured filters supported. |
| `supported_modalities` | MUST | At least `text`; may add `multilingual`, `multimodal`. |
| `pricing` | MAY | Per-query pricing (free queries acceptable). |
| `signature` | MUST | Detached signature. |

The IndexCard is at `spec/wire/index-card.schema.json`.

### 4.2 The query

A Discover query:

```json
{
  "query": "find an agent that can settle a Canton DAML trade against an Ethereum USDC payment",
  "filters": {
    "skill_categories": ["settlement", "cross-chain"],
    "payment_protocols": ["ap2", "x402"],
    "license": ["Apache-2.0", "MIT"],
    "validation_modes": ["tee", "zk"],
    "modalities": ["text"],
    "max_price_quote": {"unit": "tnzo:1e-18", "amount": "1000000000000000000"}
  },
  "limit": 10,
  "verifiability": "required"
}
```

| Field | Required | Description |
|---|---|---|
| `query` | MUST | Natural-language query string. |
| `filters` | MAY | Structured filters; index MUST support filters listed in its `supported_filters`. |
| `limit` | MAY | Max results; default 10, max 100. |
| `verifiability` | MAY | One of `none` (no proof), `signed` (signed result, default), `merkle` (Merkle inclusion proof). |

### 4.3 The response

```json
{
  "index_did": "did:tn:index-acme",
  "corpus_root_at_query": "sha256-...",
  "results": [
    {
      "rank": 1,
      "did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
      "agent_card_uri": "https://agent.example.com/.well-known/tn/agent-card.json",
      "excerpt": "Settles Canton DAML trades using Ethereum USDC via AP2 mandates...",
      "citations": [
        {"type": "agent_card", "uri": "..."},
        {"type": "skill_manifest", "uri": "...", "skill_id": "did:tn:.../canton-trade-settler@1.2.3"}
      ],
      "pricing_summary": {"unit": "tnzo:1e-18", "estimated": "750000000000000000"},
      "validation_summary": {"recent_records": 42, "modes": ["tee", "zk"], "success_rate": 0.99},
      "merkle_proof": "..." // present iff verifiability=merkle
    }
  ],
  "signed_at": "2026-05-01T00:00:00Z",
  "signature": "..."
}
```

| Field | Required | Description |
|---|---|---|
| `index_did` | MUST | Echo of index operator DID. |
| `corpus_root_at_query` | MUST | Snapshot of corpus root at query time. |
| `results` | MUST | Ranked array. |
| `results[i].did` | MUST | Result DID. |
| `results[i].excerpt` | MUST | Human-readable excerpt, max 1024 chars. |
| `results[i].citations` | MUST | At least one citation. Empty citations is non-conformant. |
| `results[i].pricing_summary` | SHOULD | If known. |
| `results[i].validation_summary` | SHOULD | If the result has a validation history. |
| `results[i].merkle_proof` | MUST iff `verifiability=merkle` | Inclusion proof against `corpus_root_at_query`. |
| `signature` | MUST | Detached signature by the index operator. |

### 4.4 Verifiability

An index that supports `verifiability=merkle` MUST publish its corpus root at predictable cadence (RECOMMENDED: every 60 seconds, or on every corpus mutation if mutations are slower). A client MAY verify a result's inclusion in the claimed corpus root by checking the Merkle proof. This binds the index to its claimed corpus and prevents silent censorship.

A query with `verifiability=merkle` against an index that does not support it MUST receive an HTTP 400 Bad Request with error code `verifiability-not-supported`.

### 4.5 Ranking

The spec does not specify ranking. An index MUST publish its inclusion criteria; ranking is the operator's product differentiation.

A user querying multiple indices MAY combine results client-side. A skilled aggregator (e.g., a DiscoverPortal at the edge) MAY federate queries to multiple indices and merge.

### 4.6 Negative results

An index MUST return results where they exist and an empty list where none are found. An empty list is a valid, signed response. The index MUST NOT silently return relaxed-filter results without indicating relaxation in the response metadata.

### 4.7 Pricing

Per-query pricing is OPTIONAL. Free queries are acceptable. Paid indices use one of the OAN-recognized payment protocols; the IndexCard advertises payment endpoints, and the query carries a payment proof if the index requires one.

### 4.8a Oblivious query (privacy-preserving discovery)

A Discover index MAY support oblivious queries via Oblivious HTTP (RFC 9458). Support is advertised via `IndexCard.supports_oblivious_query=true` and a corresponding `oblivious_query_endpoint`.

In an oblivious query:
- The client encrypts its query under the index's HPKE key (per RFC 9180) and forwards it through an OHTTP relay operated by an independent party.
- The relay strips the client's network identity (IP, TLS fingerprint) before forwarding the encrypted query to the index gateway.
- The index processes the query without learning the client's network identity; the relay learns the client's network identity but cannot read the query.

A conforming oblivious-query implementation:
- MUST use HPKE per RFC 9180 with a recommended ciphersuite (e.g., DHKEM(X25519, HKDF-SHA256), HKDF-SHA256, ChaCha20Poly1305).
- MUST publish the index's HPKE public key in the IndexCard under `oblivious_query_key`.
- MUST NOT collude between relay and index operator; deployments SHOULD use independent operators.
- MAY rate-limit oblivious queries differently from authenticated queries, since per-client identity is unavailable.

This addresses `gap-analysis-2026-05` M5.

### 4.8 Vendor neutrality (normative)

The query format MUST NOT mandate a vendor-specific embedding model, vector database, or ranking algorithm. An implementation MAY add fields under `query.extensions.<vendor>` for advanced features (rerank model, embedding type, etc.); a conformant index MUST tolerate unknown extensions (return results based on the core query).

A Discover index MUST publish a complete, machine-readable inclusion-criteria document. Opaque indices ("we index whatever we want") are non-conformant.

A Discover protocol implementation MUST NOT mandate a single canonical index. Multiple competing indices MUST be queryable from the same client without re-implementation.

## 5. Wire format

Schemas at:
- `spec/wire/index-card.schema.json`
- `spec/wire/discover-query.schema.json`
- `spec/wire/discover-response.schema.json`

## 6. Security considerations

**Index spoofing.** A malicious index returns forged results. Mitigation: every result is per-DID; the client MAY follow the citation links and re-verify the AgentCard signature directly via TNIP-001.

**Censorship.** An index silently omits results. Mitigation: `verifiability=merkle` provides cryptographic inclusion proofs; clients MAY query multiple indices and reconcile.

**Result poisoning.** An adversary registers many low-quality agents to dilute search results. Mitigation: index ranking includes ValidationRecord summaries from TNIP-005; agents with no validation history rank lower; agents with negative validation outcomes rank lower or are filtered.

**Query leakage.** A query reveals user intent to the index operator. Mitigation: §4.8a specifies oblivious query via OHTTP (RFC 9458); supporting indices MUST advertise `supports_oblivious_query` on the IndexCard. Stronger PIR mechanisms remain out of scope for v0.1; implementations MAY add them under extensions.

**Pricing manipulation.** Index advertises low pricing then upcharges per result. Mitigation: pricing is on the IndexCard, signed; per-query pricing MUST match the IndexCard's declared schedule.

**Outdated results.** A query receives stale data. Mitigation: `corpus_root_at_query` and `signed_at` are mandatory; clients SHOULD reject responses older than a freshness threshold (RECOMMENDED: 5 minutes for live agent data).

## 7. Implementation notes

Reference index implementations may be built on Turbopuffer, LanceDB, Qdrant, Weaviate, or any vector database with hybrid lexical+semantic retrieval. The wire format is independent of the index backend.

For embedding choice, the spec is silent. Implementations choose embedding models per their corpus. A common choice in 2026 is Qwen3-Embedding 4B or EmbeddingGemma 300M with Matryoshka dim truncation; the IndexCard MAY advertise the embedding model via `extensions.embedding_model` for clients that wish to align embeddings.

For ranking, hybrid retrieval (BM25 + dense) is RECOMMENDED for general-purpose indices. Specialized indices (skill-only, validation-history-only) MAY use specialized rankings.

The reference Tenzro Discover implementation indexes AgentCards, skill manifests, and Mesh blob metadata across all Tenzro nodes. Other implementations (e.g., a Perplexity-style index over the public agent web) are encouraged.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174.*
- IETF. *RFC 8785: JSON Canonicalization Scheme.*
- IETF. *RFC 9180: Hybrid Public Key Encryption (HPKE).*
- IETF. *RFC 9458: Oblivious HTTP.*
- TNIP-001 OAN Resolver.
- TNIP-005 OAN Validation.

### 8.2 Informative

- Perplexity. *Perplexity Sonar API documentation.*
- Exa.ai. *Exa search API.*
- You.com. *You.com search API.*
- Linux Foundation. *Model Context Protocol Registry.*
- Cisco AGNTCY. *Agent Directory.*
- Smithery, Glama, PulseMCP. *MCP server directories.*
