# TNIP-014: OAN Knowledge

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

OAN Knowledge specifies the wire format, issuer-binding rules, federation behavior, and disclosure semantics for **signed knowledge claims** on the Open Agent Network. A knowledge claim is a JCS-canonicalized JSON record asserting a single (subject, predicate, object) triple — or an equivalent property-graph fragment — bound to an issuer DID per TNIP-012, signed under the hybrid Ed25519+ML-DSA-65 wire signature of TNIP-012 §4.5, time-bounded by `issued_at` / `expires_at`, and optionally bound to evidence via a URI. Claims federate via TNIP-006. Sensitive evidence is disclosed selectively via TNIP-010. There is no central knowledge graph; multiple issuers MAY publish overlapping claims about the same subject, and relying parties compose them under their own trust model. Settlement for pay-walled retrieval is in TNZO per TNIP-017, with TNIP-018 and TNIP-022 as OPTIONAL binding profiles.

## 3. Motivation

Agents need a wire-level way to assert, share, and rely on structured statements about the world — that one DID controls a given asset, that a counterparty's reputation score is above a threshold, that a time-series observation occurred. Today these assertions are trapped inside each platform's database, queryable only through proprietary APIs, with no standard way to bind an assertion to its issuer, evidence, or expiry.

ERC-8004 provides a reputation-feedback primitive on Ethereum but does not define a portable claim format. Verifiable Credentials provide an issuer-bound claim envelope but are tuned for human identity attestations, not high-throughput agent-to-agent graph fragments. MCP "resources" surface knowledge per-server but have no federation, no signature, and no expiry.

OAN Knowledge fills the gap. The unit is a single signed claim. The issuer is bound by TNIP-012 identity. The transport is TNIP-006 federation. The disclosure model for sensitive evidence is TNIP-010. The protocol is type-agnostic: issuers carry whatever predicates their domain needs, namespaced. The protocol does not operate a canonical graph; it specifies a portable record that any conforming participant can verify, store, propagate, and reason over.

## 4. Specification

### 4.1 The knowledge claim

A knowledge claim is the atomic unit of OAN Knowledge. Each claim asserts exactly one (subject, predicate, object) triple. The subject is a DID or a URI. The predicate is a namespaced identifier. The object is a DID, a URI, or a typed literal value.

A claim MUST carry:

- an `issuer_did` identifying the asserting party;
- a `subject` the claim is about;
- a `predicate` identifying the property being asserted;
- an `object` (DID, URI, or literal);
- an `issued_at` and `expires_at` bounding the claim's validity window;
- a `signature` over the JCS canonicalization of the record;
- a `confidence` value in the closed interval `[0.0, 1.0]` signed by the issuer.

A claim MAY carry an `evidence_uri` pointing at the data the claim summarizes, and a `disclosure_terms_ref` per TNIP-010 if the evidence is restricted.

Confidence is a **signed property of the claim**. It is not server-computed and not adjusted by intermediaries. Multiple issuers MAY publish overlapping claims with different confidence values; relying parties compose them under their own rules (§4.7).

### 4.2 The KnowledgeClaim wire record

A `KnowledgeClaim` is a JSON document with the following top-level fields. The full JSON Schema is at `spec/wire/knowledge-claim.schema.json`.

| Field | Type | Required | Description |
|---|---|---|---|
| `claim_id` | string | MUST | Stable identifier for this claim. SHOULD be the multibase-encoded SHA-256 of the JCS canonicalization with `signature` removed. |
| `issuer_did` | string (DID) | MUST | Issuer of the claim. SHOULD use `did:tn:` per TNIP-001. The DID's `IdentityRecord` per TNIP-012 MUST be resolvable. |
| `subject` | string | MUST | DID or URI the claim is about. |
| `predicate` | string | MUST | Namespaced predicate identifier (e.g., `tn:reputation/score`, `tn:asset/controlled-by`, `acme:risk/tier`). The namespace before the `:` MUST be either `tn` (reserved for predicates defined by TNIP specs) or an issuer-chosen namespace. |
| `object` | object | MUST | Typed object value. MUST contain exactly one of `did`, `uri`, or `literal`. A `literal` MUST carry a `value` and a `type` (one of `string`, `integer`, `number`, `boolean`, `iso8601`). |
| `confidence` | number | MUST | Issuer-signed confidence in `[0.0, 1.0]`. |
| `issued_at` | string (ISO 8601 UTC) | MUST | When the issuer signed this claim. |
| `expires_at` | string (ISO 8601 UTC) | MUST | When the claim ceases to be valid and MUST be re-fetched or considered stale. |
| `evidence_uri` | string (URI) | MAY | Pointer to the data the claim summarizes. |
| `disclosure_terms_ref` | string (URI) | MAY | Reference to a TNIP-010 disclosure-terms record gating retrieval of `evidence_uri`. |
| `signature` | object | MUST | Detached signature over the JCS canonicalization of this record with `signature` removed. |

Canonical serialization for signing is JCS (RFC 8785). Implementations MUST use JCS; ad-hoc canonicalization MUST NOT be used.

A claim whose `expires_at` is earlier than its `issued_at` is malformed and MUST be rejected. A claim whose `confidence` falls outside `[0.0, 1.0]` is malformed and MUST be rejected.

### 4.3 Issuer binding and signature requirements

The `issuer_did`'s `IdentityRecord` per TNIP-012 MUST be resolvable at verification time. The `signature` MUST verify under one of the issuer's `authentication` verification methods. Signature wire format and the hybrid Ed25519+ML-DSA-65 dispatch tag follow TNIP-012 §4.5 verbatim; this spec does not redefine them.

A relying party MUST reject a claim whose:

- `issuer_did` does not resolve;
- issuer's `lifecycle_state` is not `active` at the time of the relying party's evaluation;
- `signature` does not verify under one of the issuer's `authentication` methods at the time the claim was issued;
- `issued_at` is in the future of the relying party's wall clock (subject to a small skew tolerance, RECOMMENDED 60 seconds);
- `expires_at` has passed.

A relying party MAY accept a claim whose issuer is `frozen` for read-only purposes but MUST NOT treat such a claim as authoritative for new consequential operations.

An issuer whose identity is `revoked` per TNIP-012 §4.7 invalidates all of that issuer's outstanding claims. Relying parties consuming the TNIP-006 `identity_revocation` cascade MUST purge or quarantine cached claims from the revoked issuer within the cascade-bound time (RECOMMENDED 60 seconds).

### 4.4 Federation and propagation

Claims propagate via TNIP-006 federation broadcast. There is no central knowledge graph and no canonical registry of claims. A federation participant MAY operate a claim cache, a claim index, or a query endpoint, and MAY re-broadcast claims it receives, but MUST NOT mutate the signed record.

The TNIP-006 envelope for a knowledge claim is:

| Field | Type | Required | Description |
|---|---|---|---|
| `event_type` | string | MUST | `"knowledge_claim"`. |
| `claim` | object | MUST | The `KnowledgeClaim` record verbatim, with its issuer signature intact. |
| `relay_did` | string (DID) | MUST | DID of the federation member relaying this event. |
| `relayed_at` | string (ISO 8601 UTC) | MUST | When this relay signed the envelope. |
| `relay_signature` | object | MUST | Detached signature by the relay over the JCS canonicalization of this envelope with `relay_signature` removed. |

The relay signature attests the relay's role in propagation; it does not bear on the claim's authenticity, which is determined solely by the issuer's signature inside `claim`. A receiver MUST verify the issuer signature on `claim` regardless of how many relay hops the envelope traversed.

A claim that is identical (by `claim_id`) to one already in a participant's cache is a no-op on receipt and MUST NOT cause amplification. Federation fan-out, dedup, and back-off behavior are defined by TNIP-006.

### 4.5 Selective disclosure

When a claim summarizes data the issuer cannot publish in the clear — proprietary datasets, PII-adjacent records, embargoed observations — the issuer publishes the claim in **redacted** form: the claim record itself remains in the clear (predicate, object, confidence, `expires_at`), but the `evidence_uri` is gated by a TNIP-010 disclosure-terms reference at `disclosure_terms_ref`.

A relying party that wishes to fetch the evidence MUST follow the disclosure-terms flow per TNIP-010: present a credential or counter-claim demonstrating eligibility, and upon issuer approval, retrieve the evidence over an authenticated channel. The issuer's disclosure-terms record SHOULD enumerate the eligibility criteria, the retention obligations placed on the recipient, and any settlement requirement.

A claim that omits `evidence_uri` is not malformed; the issuer MAY publish a claim whose evidence is unspecified. A claim with `evidence_uri` but no `disclosure_terms_ref` indicates the evidence is openly retrievable.

### 4.6 Resolution and discovery

An agent's AgentCard per TNIP-001 MAY advertise a `knowledge_claims_endpoint` URI. The endpoint MUST accept a query of the shape:

| Query parameter | Type | Required | Description |
|---|---|---|---|
| `subject` | string | MAY | Filter to claims about this subject. |
| `predicate` | string | MAY | Filter to claims with this predicate. |
| `issuer_did` | string | MAY | Filter to claims signed by this issuer. |
| `as_of` | string (ISO 8601 UTC) | MAY | Return only claims valid at this instant (`issued_at <= as_of < expires_at`). |
| `limit` | integer | MAY | Maximum claims to return. |

The endpoint MUST return claims in their canonical JCS form with the issuer signature intact. The endpoint MUST NOT return claims it cannot verify under §4.3. The endpoint MAY require settlement per §4.8 before returning results.

Discovery beyond the per-AgentCard endpoint is via TNIP-006 federation: a participant MAY query peer federation members for claims matching a filter, subject to peer policy.

### 4.7 Composition

Multiple issuers MAY publish overlapping or contradictory claims about the same `(subject, predicate)` pair. The protocol does not pick a winner. A relying party composes claims under its own trust model. Conforming composition strategies include:

- **Issuer-weighted average.** Weight each issuer's confidence by a relying-party-maintained trust score.
- **Most-recent-wins.** Take the claim with the latest `issued_at` from a trusted issuer set.
- **Quorum.** Require N independent issuers to assert the same `object` within a relying-party-defined window before accepting.
- **Issuer-pinned.** Accept only claims from an explicitly enumerated issuer allow-list.

The protocol does not mandate any of these strategies and does not provide a composed-claim record type. A relying party that wishes to publish its composed view MAY do so as its own first-party claim under its own `issuer_did`; the composed claim then federates like any other and is verifiable in turn.

### 4.8 Settlement

Claims themselves are free to publish; the wire protocol does not require settlement for issuing or relaying a claim. A claim **endpoint** that requires payment for retrieval MUST settle in TNZO per TNIP-017. Binding profiles for the payment exchange are OPTIONAL:

- **TNIP-022 (x402-over-HTTP)** MAY be used when the endpoint is reached over HTTP and the relying party is a stateless one-shot consumer.
- **TNIP-018 (Tempo)** MAY be used when the endpoint is reached via Tempo settlement rails.
- Other binding profiles MAY be added by future TNIPs.

A claims endpoint that requires payment MUST advertise the binding profile and price in its AgentCard per TNIP-001. Knowledge marketplaces — listing, indexing, ranking, and monetizing claim feeds — are an application of TNIP-015 and are not redefined here.

### 4.9 Vendor neutrality (normative)

The protocol MUST NOT restrict claim issuance to specific organizations. Any party operating a conforming issuer may publish claims for predicates it controls in its own namespace and for the `tn:` predicates defined by TNIP specs.

The protocol does not define entity-type enums, source registries, or upstream data-vendor lists. It does not specify embedding dimensions, vector indexing strategies, or storage engines. It does not mandate a central orchestrator. An implementation that restricts issuance to a curated source allow-list, that imposes a fixed entity-type enum on the wire, or that requires participants to use a single storage backend is non-conformant.

The wire is type-agnostic. Issuers carry whatever predicates their domain needs. The relying party decides what to trust.

## 5. Wire format

The `KnowledgeClaim` JSON Schema is at `spec/wire/knowledge-claim.schema.json`. The schema is normative; this section is illustrative.

```json
{
  "claim_id": "z6Mk7QcL9wA2v8K3F1bH5pN4tR3xY2sQ8mE6jB9uV1aD0cX",
  "issuer_did": "did:tn:9b3d7e8a-1c20-4f2c-8a5e-7e8a1c209b3d",
  "subject": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "predicate": "tn:reputation/score",
  "object": {
    "literal": {
      "value": 0.92,
      "type": "number"
    }
  },
  "confidence": 0.85,
  "issued_at": "2026-05-12T08:30:00Z",
  "expires_at": "2026-05-19T08:30:00Z",
  "evidence_uri": "https://issuer.example/.well-known/tn/evidence/z6Mk7QcL9wA2v8K3",
  "disclosure_terms_ref": "https://issuer.example/.well-known/tn/disclosure-terms/reputation-feed",
  "signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "created": "2026-05-12T08:30:00Z",
    "verificationMethod": "did:tn:9b3d7e8a-1c20-4f2c-8a5e-7e8a1c209b3d#key-1",
    "proofValue": "z5kBQ4..."
  }
}
```

A claim asserting a structured object replaces the `object.literal` shape with `object.did` or `object.uri`. A claim with no evidence omits both `evidence_uri` and `disclosure_terms_ref`.

The TNIP-006 federation envelope schema is at `spec/wire/knowledge-claim-event.schema.json`.

## 6. Security considerations

**Forged-issuer claim.** An adversary publishes a claim with a forged `issuer_did` and a signature it cannot produce. Mitigation: the issuer signature MUST verify under the issuer's TNIP-012 `authentication` verification methods at claim-issuance time. A relying party that observes a signature failure MUST discard the claim and SHOULD NOT propagate it.

**Replay of expired claim.** An adversary re-publishes an old claim whose `object` is no longer accurate, exploiting downstream caches. Mitigation: every claim carries `issued_at` and `expires_at`; relying parties MUST reject claims past `expires_at` and SHOULD enforce conservative cache TTLs no longer than the claim's remaining lifetime. Long-lived claims (e.g., `expires_at` more than a year out) SHOULD be regarded skeptically by relying parties whose decisions depend on freshness.

**Evidence-link poisoning.** An issuer publishes a claim with an `evidence_uri` that returns content not matching the claim's `object`, or returns content that varies over time. Mitigation: issuers SHOULD use content-addressed URIs for evidence (`tenzro://blob/<hash>` per the Tenzro URI scheme, IPFS CIDs, or similar). Relying parties retrieving evidence SHOULD verify the retrieved content's hash against the URI's content-address component before relying on it. A claim whose evidence has been tampered with MUST NOT cause the relying party to accept the claim's `object`.

**Federation cascade poisoning.** An adversary signs an `issuer_did` of an obscure but real identity, then floods federation with low-quality claims to amplify a contradictory `object` against a high-quality issuer's claim. Mitigation: composition strategies (§4.7) MUST be the relying party's defense — issuer-weighted average, quorum, or issuer-pinned strategies all defeat amplification by an adversary the relying party does not trust. Relays MUST apply TNIP-006 fan-out limits to bound the bandwidth cost of an amplification attempt; relays MAY apply per-issuer rate limits.

**Issuer revocation lag.** A revoked issuer's claims remain in caches after revocation cascades. Mitigation: relying parties MUST consume the TNIP-006 `identity_revocation` cascade and MUST purge or quarantine claims from the revoked issuer within the cascade-bound time. For consequential operations, relying parties SHOULD re-resolve the issuer at action time regardless of cache state, per TNIP-012 §4.7.

**Disclosure-terms bypass.** A relying party retrieves evidence behind a TNIP-010 disclosure-terms gate without satisfying the terms, by intercepting an authenticated channel. Mitigation: evidence-bearing endpoints MUST be served over TLS 1.3 or later, MUST enforce the disclosure-terms credential check at the endpoint (not at the proxy), and SHOULD log fulfilled disclosures for audit.

**OWASP Agentic Top 10 contribution.** The signed-claim model contributes to mitigations for data integrity (every claim is issuer-bound), supply-chain trust in agent decision inputs (the relying party composes under explicit trust rules rather than ingesting opaque feeds), and tool/data poisoning (composition strategies defang single-source amplification).

## 7. Implementation notes

A minimum-viable claim issuer is small: a JCS canonicalizer, a hybrid Ed25519/ML-DSA-65 signer per TNIP-012 §4.5, a stable `claim_id` generator (SHA-256 over the canonical form with signature stripped), and a TNIP-006 publisher. A minimum-viable claim consumer adds: a JSON-Schema validator against `knowledge-claim.schema.json`, an issuer resolver per TNIP-001/TNIP-012, a signature verifier, and a relying-party-chosen composition strategy from §4.7.

Storage of claims is an implementation choice. Relying parties MAY keep claims in a relational database, a key-value store, a graph database, a vector index, or any combination. The wire does not specify storage. Indexing by `(subject, predicate)`, by `issuer_did`, and by `expires_at` covers the query shapes of §4.6.

Cache TTLs SHOULD be bounded above by the claim's `expires_at` and SHOULD be invalidated immediately on receipt of a `identity_revocation` cascade naming the issuer. For consequential operations (settlement decisions, identity authorization, downstream signing), implementations SHOULD bypass the cache and re-resolve.

An issuer publishing the same `(subject, predicate)` repeatedly over time SHOULD allow `claim_id` to differ across issuances (because `issued_at` differs and is part of the canonical form). Relying parties indexing by `(subject, predicate, issuer_did)` will see a time series; the most recent unexpired claim is the issuer's current assertion.

Implementations are encouraged to expose a claim retrieval interface alongside their TNIP-001 AgentCard retrieval interface at `/.well-known/tn/knowledge-claims/`.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- W3C. *Decentralized Identifiers (DIDs) v1.0.* W3C Recommendation, 2022.
- TNIP-001 OAN Resolver.
- TNIP-006 OAN Federation.
- TNIP-010 OAN Credentials Profile.
- TNIP-012 OAN Identity.
- TNIP-017 OAN Settlement (TNZO binding).

### 8.2 Informative

- TNIP-015 OAN Marketplaces.
- TNIP-018 OAN Tempo Binding Profile.
- TNIP-022 OAN x402 Binding Profile.
- Ethereum. *ERC-8004: Trustless Agents.* Mainnet 2026-01-29.
- Linux Foundation. *Agent-to-Agent Protocol.*
- Anthropic. *Model Context Protocol Specification.*
- OWASP. *Agentic Security Top 10.* 2026.
- W3C. *Verifiable Credentials Data Model 2.0.*
- NIST. *FIPS 204: Module-Lattice-Based Digital Signature Standard (ML-DSA).* 2024.
