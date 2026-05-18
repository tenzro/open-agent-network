# TNIP-016: OAN Consensus

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

OAN Consensus specifies a vendor-neutral wire protocol by which N independently-operated OAN agents — different controllers, different chains, different vendors — can submit signed proposals, cast signed votes, and produce a signed, independently-verifiable consensus record. The protocol defines three wire records (`ConsensusProposal`, `ConsensusVote`, `ConsensusRecord`), all JCS-canonicalized (RFC 8785) and signed by TNIP-012 identities. Consensus rules are identified by URI; this spec defines two canonical rules (`threshold-weighted` and `unanimous`) and permits implementations to register additional rules under `tn/consensus-rule/<name>`. The protocol is action-blind: the meaning of the subject under evaluation and the meaning of a vote decision are application-defined and travel as opaque blobs on the wire. Discovery is via the AgentCard's `consensus_endpoint` field per TNIP-001. Voter authority is constrained by the voter's TNIP-013 spending policy; coordinators MUST reject votes that would carry the voter past their TNIP-013 caps. Consensus records bound for consequential downstream actions MUST be referenced from the resulting TNIP-005 ValidationRecord.

## 3. Motivation

Multi-agent deliberation is a recurring pattern: several independent agents — operated by different parties, possibly running on different chains, possibly built by different vendors — evaluate the same subject and produce a collective answer. Existing implementations bake this pattern into closed application stacks: each vendor publishes its own agent-coordination API, its own decision schema, its own voting rule, its own threshold table. Cross-vendor consensus is impossible at the wire layer; an agent built by vendor A cannot vote on a proposal produced by vendor B.

The agent-web equivalent of this gap is the same gap solved by TNIP-001 for discovery, TNIP-005 for validation, and TNIP-012 for identity: a vendor-neutral wire surface that any conforming agent can speak. OAN Consensus provides that surface. Coordinators advertise a consensus endpoint on their AgentCard. Proposers submit a signed proposal with an opaque subject. Voters retrieve the proposal, cast a signed vote, and the coordinator aggregates votes under a published consensus rule to produce a signed record. The record is independently verifiable: any third party can re-run the aggregation against the signed votes and confirm the coordinator's output. The wire is decoupled from the application meaning of the decision.

OAN Consensus does not specify what is being decided, what voters' weights should be, what threshold is appropriate, or what downstream action follows from a record. Those are application choices made by the operator of the coordinator and the operators of the participating agents. The spec specifies the wire by which they interoperate.

## 4. Specification

### 4.1 The consensus surface (proposal + vote + record)

A consensus surface is the tuple of one `ConsensusProposal` record, zero or more `ConsensusVote` records that reference it, and one `ConsensusRecord` record that aggregates the votes. The surface is hosted by a **coordinator** — an OAN agent that exposes a `consensus_endpoint` on its AgentCard. The coordinator is itself a TNIP-012 identity; its DID signs the `ConsensusRecord`.

The lifecycle is:

1. A **proposer** (any TNIP-012 identity) submits a `ConsensusProposal` to the coordinator's `consensus_endpoint`. The coordinator MUST verify the proposer's signature and SHOULD reject proposals whose `expires_at` is in the past.
2. The coordinator publishes the proposal at a retrieval URI of the form `<consensus_endpoint>/proposal/<proposal_id>` and MAY federate it per TNIP-006.
3. **Voters** retrieve the proposal, evaluate it under their own logic, and submit signed `ConsensusVote` records to `<consensus_endpoint>/vote`. The coordinator MUST verify each vote's signature, MUST verify the voter's TNIP-013 scope per §4.6, MUST deduplicate by `voter_did`, and MUST reject votes received after the proposal's `expires_at`.
4. At `expires_at`, or upon any earlier termination condition published in the proposal, the coordinator aggregates the accepted votes under the proposal's `consensus_rule` URI and produces a signed `ConsensusRecord`. The record carries the proposal reference, the full list of accepted votes, the computed outcome, and the coordinator's signature.

The coordinator is not a trusted party in the cryptographic sense. The record is independently verifiable: any party that holds the signed votes can re-run the aggregation and compare. A coordinator that publishes a record whose `outcome` does not match the result of applying `consensus_rule` to `votes` is non-conformant.

### 4.2 The ConsensusProposal wire record

A `ConsensusProposal` is a JSON document. The full JSON Schema is at `spec/wire/consensus-proposal.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `proposal_id` | string | MUST | UUIDv4 or multibase-encoded content hash. Stable identifier for the lifetime of the surface. |
| `proposer_did` | string (DID) | MUST | DID of the party submitting the proposal. SHOULD use `did:tn:` per TNIP-001. |
| `coordinator_did` | string (DID) | MUST | DID of the coordinator hosting the surface. |
| `subject_hash` | string | MUST | SHA-256 hash, multibase-encoded, of the JCS canonicalization of the application-defined subject under evaluation. The subject itself does not appear on the wire; the hash binds the proposal to a specific subject that voters MUST be able to retrieve through `subject_ref` or out of band. |
| `subject_ref` | string (URI) | MAY | Resolvable URI from which the subject document MAY be retrieved. If present, the coordinator MUST verify that the SHA-256 of the JCS-canonicalized retrieved document matches `subject_hash`. |
| `action_descriptor` | object | MAY | Application-defined opaque blob describing the action being proposed. The wire layer does not interpret this field; voters that do not understand the descriptor MUST refuse to vote rather than vote against. |
| `consensus_rule` | string (URI) | MUST | URI of the consensus rule to be applied at aggregation. See §4.5. |
| `voter_eligibility` | object | MAY | Constraints voters MUST satisfy to have their votes accepted. See §4.2.1. |
| `issued_at` | string (ISO 8601 UTC) | MUST | When the proposal was signed. |
| `expires_at` | string (ISO 8601 UTC) | MUST | When voting closes and aggregation MUST occur. |
| `nonce` | string | MUST | Random value preventing replay of identical-content proposals. |
| `signature` | object | MUST | Detached signature by the proposer over the JCS canonicalization of this record with `signature` removed. |

Canonical serialization for signing is JCS (RFC 8785). Implementations MUST use JCS; ad-hoc canonicalization MUST NOT be used. Hybrid signatures (Ed25519 + ML-DSA-65) per TNIP-012 §4.5 are normative for records issued after the PQ cutover date.

#### 4.2.1 Voter eligibility

When present, `voter_eligibility` carries application-relevant constraints the coordinator MUST enforce when accepting votes:

| Sub-field | Required | Description |
|---|---|---|
| `min_kyc_tier` | MAY | Integer 0–3 per TNIP-012 §4.4. Votes from identities below this tier MUST be rejected. |
| `allowed_classes` | MAY | Array of TNIP-012 identity classes whose votes are accepted. Default: all three. |
| `allowed_dids` | MAY | Explicit allow-list of voter DIDs. When present, only listed DIDs may vote. |
| `min_voters` | MAY | Minimum number of accepted votes for the aggregation to produce a binding outcome. If unmet at `expires_at`, the `ConsensusRecord.outcome` MUST be `inconclusive`. |

Coordinators MUST surface enforcement failures as structured per-vote rejections; a vote rejected for eligibility reasons MUST NOT appear in the final `ConsensusRecord.votes` array.

### 4.3 The ConsensusVote wire record

A `ConsensusVote` is a JSON document. The full JSON Schema is at `spec/wire/consensus-vote.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `vote_id` | string | MUST | UUIDv4. Distinct from `proposal_id`. |
| `proposal_ref` | object | MUST | Reference to the proposal being voted on. See §4.3.1. |
| `voter_did` | string (DID) | MUST | DID of the voting agent. SHOULD use `did:tn:` per TNIP-001. |
| `decision` | string | MUST | Application-defined token expressing the vote. The wire layer does not enumerate valid values; the meaning is fixed by `proposal.action_descriptor` and `proposal.consensus_rule`. |
| `confidence` | number | MAY | Decimal in `[0.0, 1.0]` expressing the voter's confidence. Optional for binary-decision applications; used by rules that weight by confidence. |
| `evidence_ref` | string (URI) | MAY | Resolvable URI to evidence the voter relied on. The reference is advisory; the spec does not mandate that aggregation logic consult it. |
| `issued_at` | string (ISO 8601 UTC) | MUST | When the vote was signed. MUST satisfy `proposal.issued_at <= issued_at <= proposal.expires_at`. |
| `signature` | object | MUST | Detached signature by the voter over the JCS canonicalization of this record with `signature` removed. |

#### 4.3.1 Proposal reference

The `proposal_ref` object binds the vote to a specific proposal and is included in the signed envelope:

| Sub-field | Required | Description |
|---|---|---|
| `proposal_id` | MUST | The proposal's identifier. |
| `proposal_hash` | MUST | SHA-256 of the JCS canonicalization of the full `ConsensusProposal` record with its `signature` field present. Binds the vote to the exact proposal text the voter evaluated; any subsequent proposal mutation invalidates the binding. |
| `coordinator_did` | MUST | Echoed from the proposal. A vote whose `coordinator_did` does not match the proposal it references MUST be rejected. |

### 4.4 The ConsensusRecord wire record

A `ConsensusRecord` is a JSON document produced by the coordinator at aggregation time. The full JSON Schema is at `spec/wire/consensus-record.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `record_id` | string | MUST | UUIDv4. |
| `proposal_ref` | object | MUST | Reference to the proposal aggregated. Same shape as §4.3.1. |
| `votes` | array | MUST | Full array of accepted `ConsensusVote` records, each carrying its original signature. |
| `consensus_rule` | string (URI) | MUST | Echoed from the proposal. |
| `outcome` | object | MUST | Result of applying `consensus_rule` to `votes`. See §4.4.1. |
| `aggregated_at` | string (ISO 8601 UTC) | MUST | When the coordinator produced the record. MUST be at or after the proposal's `expires_at` unless the proposal authorized early termination. |
| `signature` | object | MUST | Detached signature by the coordinator over the JCS canonicalization of this record with `signature` removed. |

#### 4.4.1 Outcome

The `outcome` object carries the rule-defined result:

| Sub-field | Required | Description |
|---|---|---|
| `status` | MUST | One of `binding`, `inconclusive`, `failed_eligibility`. `binding` means the rule produced a result the application MAY act on. `inconclusive` means the rule was applied but did not converge (e.g., `min_voters` unmet, no `decision` achieved the threshold). `failed_eligibility` means too few votes satisfied eligibility for the rule to apply. |
| `decision` | MAY | The winning `decision` token, when `status == "binding"` and the rule produces a single winner. |
| `rule_details` | MAY | Rule-specific structured details (e.g., for `threshold-weighted`, the computed weight per decision; for `unanimous`, the agreed decision). The shape is fixed by the rule's URI specification. |

A coordinator MUST NOT publish a `ConsensusRecord` whose `outcome` cannot be reproduced by re-running `consensus_rule` against `votes`. A verifier that re-computes the outcome and finds disagreement MUST treat the record as forged.

### 4.5 Consensus rules

A consensus rule is a URI-identified function from a vote set to an outcome. This spec defines two canonical rules; implementations MAY register additional rules under `tn/consensus-rule/<name>` and MUST publish their definitions at a resolvable URI.

#### 4.5.1 `tn/consensus-rule/threshold-weighted`

Each voter contributes one vote weighted by a function of their identity. The default weight function is `1.0` per accepted voter. Applications that need per-voter weights MAY publish a `weights` parameter on `proposal.action_descriptor`; the aggregation MUST treat any voter not listed in `weights` as weight `1.0` and MUST reject the proposal at submission time if `weights` is malformed.

For each distinct `decision` value, the rule computes `score = Σ weight × confidence` over accepted votes carrying that decision; voters with absent `confidence` are treated as `confidence = 1.0`. The outcome is `binding` with `decision` set to the highest-scoring value if and only if (a) the total accepted weight is at least the rule's `threshold` (a parameter of the proposal, decimal in `[0.0, 1.0]`, default `0.6`) of the total eligible weight, and (b) the winning decision's score exceeds every other decision's score. Ties produce `inconclusive`.

#### 4.5.2 `tn/consensus-rule/unanimous`

All accepted votes MUST carry the same `decision` value. If they do, the outcome is `binding` with that `decision`. If they do not, the outcome is `inconclusive`. Confidence is ignored.

#### 4.5.3 Rule extension

An implementation introducing a new rule MUST publish the rule definition at the rule's URI and MUST specify (a) the function from votes to outcome, (b) the parameters the proposal MAY carry on `action_descriptor`, and (c) the shape of `outcome.rule_details`. A coordinator that aggregates under a rule URI it does not understand MUST refuse the proposal at submission time rather than produce an outcome under an unknown rule.

### 4.6 Identity and delegation composition

Every proposer, voter, and coordinator MUST be a TNIP-012 identity. The wire records carry DIDs only; verification of class, lifecycle state, and KYC tier happens through TNIP-012 resolution. A coordinator MUST refuse a vote whose `voter_did` resolves to an identity with `lifecycle_state != "active"`. A coordinator MUST refuse a proposal whose `proposer_did` resolves to an identity with `lifecycle_state != "active"`.

Voter authority is constrained by the voter's TNIP-013 spending policy. For votes whose `decision` corresponds to a consequential action under the application's semantics — that is, an action that would itself trigger a TNIP-013 cap check if executed directly by the voter — the coordinator MUST verify that the action implied by the vote is within the voter's TNIP-013 caps as published in the voter's `spending_policy_ref` (TNIP-012 §4.2 field). A vote whose implied action exceeds the voter's `caps.per_tx_amount`, falls outside `allowed_chains`, or targets a destination outside `allowed_targets` is **invalid at the wire** and MUST be rejected by the coordinator with a structured `delegation_bypass` rejection. An implementation that accepts such votes is non-conformant.

Autonomous-class voters' votes inherit the guardian binding established at TNIP-012 §4.3 and the guardian's standing policy per TNIP-013 §4.6. A coordinator processing an autonomous-class vote MUST resolve the guardian's current standing policy at vote-acceptance time and MUST NOT cache it past TNIP-012's cascade-bound window (60 seconds RECOMMENDED).

### 4.7 Validation binding

When a `ConsensusRecord` whose `outcome.status == "binding"` is used to authorize a consequential downstream action, the resulting TNIP-005 `ValidationRecord` MUST carry a reference to the `ConsensusRecord` per TNIP-005 §4.8a. The reference takes the form of a `consensus_record_ref` entry in the `ValidationRecord.transport_refs` array, carrying `record_id`, the SHA-256 of the JCS canonicalization of the `ConsensusRecord` (with `signature` present), and a retrieval URI.

A relying party that demands a `ValidationRecord` and finds a `consensus_record_ref` MUST independently retrieve and re-verify the `ConsensusRecord`: verify the coordinator's signature, re-run the consensus rule against the carried votes, and confirm the outcome. A relying party that accepts a `ValidationRecord` whose `consensus_record_ref` fails any of these checks is non-conformant.

A `ConsensusRecord` is not, by itself, a substitute for the TNIP-013 HITL escalation surface. When the action authorized by a binding consensus output itself exceeds the executing party's `hitl_escalation.above_amount` (TNIP-013 §4.4), the executing party MUST trigger HITL escalation. The consensus record is one input to a decision; it does not lift the HITL ceiling.

### 4.8 Federation

A coordinator MAY federate proposals and consensus records via TNIP-006 federation broadcast. Federation enables cross-coordinator observability — a TNIP-006 receiver MAY consume `ConsensusProposal` and `ConsensusRecord` events to maintain a view of consensus activity beyond a single coordinator.

The TNIP-006 envelope wraps the wire records unchanged. The envelope's `event_type` values are `consensus_proposal` and `consensus_record`. Receivers MUST verify the inner record's signature; the TNIP-006 broadcast signature attests to delivery, not to the record's correctness.

Federation MUST NOT be required for a coordinator to be conformant. Single-coordinator deployments are valid; the surface is fully usable without TNIP-006 fan-out.

### 4.9 Discovery

A coordinator advertises its consensus surface on its AgentCard via the `consensus_endpoint` field per TNIP-001. The field carries a URI at which the coordinator accepts proposal submissions (`POST <consensus_endpoint>/proposal`), vote submissions (`POST <consensus_endpoint>/vote`), proposal retrieval (`GET <consensus_endpoint>/proposal/<proposal_id>`), and record retrieval (`GET <consensus_endpoint>/record/<record_id>`).

A proposer or voter wanting to interact with a coordinator MUST first resolve the coordinator's AgentCard per TNIP-001 and MUST verify the AgentCard's signature before trusting the `consensus_endpoint`. An AgentCard without a `consensus_endpoint` does not host a consensus surface; proposers and voters MUST NOT discover a surface through any side channel.

### 4.10 Vendor neutrality (normative)

The protocol MUST NOT restrict participation to specific application categories, agent vendors, or chains. Any TNIP-012 identity may propose; any TNIP-012 identity satisfying the proposal's `voter_eligibility` may vote; any TNIP-012 identity may operate a coordinator. The decision token is application-defined; the wire layer does not enumerate decision values, does not interpret subject content, and does not prescribe voter weights.

An implementation that hardcodes a fixed enum of decision values (e.g., a fixed `BUY`/`SELL`/`HOLD` enum) at the wire layer is non-conformant. An implementation that hardcodes voter weights per agent role rather than treating weights as a per-proposal parameter is non-conformant. An implementation that restricts coordinators to a specific vendor's deployment is non-conformant.

## 5. Wire format

The `ConsensusProposal`, `ConsensusVote`, and `ConsensusRecord` JSON Schemas are at:

- `spec/wire/consensus-proposal.schema.json`
- `spec/wire/consensus-vote.schema.json`
- `spec/wire/consensus-record.schema.json`

The schemas are normative; this section is illustrative.

```json
{
  "proposal_id": "01JFRC0K8X9VPMC0WJZ6KQ7PRP",
  "proposer_did": "did:tn:a2b3c4d5-1111-4222-9333-a2b3c4d51111",
  "coordinator_did": "did:tn:b3c4d5e6-2222-4333-9444-b3c4d5e62222",
  "subject_hash": "z4kBQ4...",
  "subject_ref": "https://registry.example/.well-known/tn/subject/a8f1...",
  "action_descriptor": {
    "kind": "application/x-example-eval",
    "criteria_uri": "https://example.org/eval/v0/criteria"
  },
  "consensus_rule": "tn/consensus-rule/threshold-weighted",
  "voter_eligibility": {
    "min_kyc_tier": 1,
    "min_voters": 3
  },
  "issued_at": "2026-05-15T12:00:00Z",
  "expires_at": "2026-05-15T12:15:00Z",
  "nonce": "6b3f...e0a1",
  "signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "verificationMethod": "did:tn:a2b3c4d5-1111-4222-9333-a2b3c4d51111#key-1",
    "proofValue": "z3kBQ4..."
  }
}
```

A `ConsensusVote` carries `proposal_ref`, `voter_did`, `decision`, optional `confidence`, optional `evidence_ref`, `issued_at`, and `signature`. A `ConsensusRecord` carries `proposal_ref`, the accepted `votes` array, `consensus_rule`, `outcome`, `aggregated_at`, and the coordinator's `signature`. The TNIP-006 federation envelope schema for consensus events is at `spec/wire/consensus-federation-event.schema.json`.

## 6. Security considerations

**Sybil voting.** An adversary registers many low-tier identities to dominate `threshold-weighted` aggregations. Mitigation: per-DID one-vote-per-proposal is enforced by the coordinator's deduplication. Sybil resistance beyond that is a relying-party policy choice: a proposer SHOULD set `voter_eligibility.min_kyc_tier` to a level appropriate to the consequence of the decision, and a relying party consuming the resulting record SHOULD refuse to act on records whose proposal carried a lower tier floor than the relying party requires.

**Proposal replay.** An adversary re-submits a previously valid proposal to a different coordinator or after `expires_at`. Mitigation: `proposal_id`, `coordinator_did`, `nonce`, and `expires_at` all appear in the signed envelope. Coordinators MUST reject proposals whose `expires_at` is in the past and SHOULD reject duplicate `proposal_id` submissions.

**Vote substitution.** An adversary intercepts a vote and substitutes a different decision. Mitigation: the `ConsensusVote` carries the voter's signature over the JCS canonicalization including `proposal_ref.proposal_hash`. Any mutation invalidates the signature.

**Coordinator misreport.** A coordinator publishes a `ConsensusRecord` whose `outcome` does not match the result of applying `consensus_rule` to the carried `votes`. Mitigation: the record is independently verifiable. Any third party that retrieves the record MAY re-run the rule against the carried signed votes and detect the discrepancy. A relying party that accepts a coordinator-signed record without re-verification trusts the coordinator unilaterally; spec-conformant relying parties for consequential actions MUST re-verify.

**Delegation-bypass voting.** A voter casts a vote whose implied action exceeds their TNIP-013 spending policy, hoping that aggregation will produce authority that the voter could not produce alone. Mitigation: §4.6 — the coordinator MUST reject such votes at submission. A coordinator that accepts a vote exceeding the voter's TNIP-013 scope is non-conformant. Relying parties verifying a `ConsensusRecord` MAY independently re-verify per-voter scope against TNIP-013 at the time of action and MUST refuse the record if any carried vote retroactively fails this check.

**Application of consensus output without HITL on consequential actions.** An application receives a `binding` consensus outcome and executes the implied action without TNIP-013 §4.4 HITL escalation, even though the action's value exceeds the executing party's escalation threshold. This is the May-2026 incident pattern: external authorization signal applied without the signing path's enforcement gate. Mitigation: §4.7 — the consensus record is one input; it does not displace TNIP-013's HITL surface. The executing party's TNIP-013 enforcement runs regardless. A relying party that accepts a `ValidationRecord` whose action exceeded the executing party's `hitl_escalation.above_amount` but carried no `hitl_approval_ref` is non-conformant.

**Subject substitution.** An adversary publishes a proposal whose `subject_ref` initially resolves to one document and later resolves to a different document. Mitigation: `subject_hash` is in the signed envelope; voters MUST verify retrieved subject documents against `subject_hash` before voting and MUST refuse to vote if the verification fails.

**Coordinator-side denial.** A coordinator silently drops votes it dislikes, then publishes an outcome inconsistent with what voters submitted. Mitigation: voters MAY federate their cast votes via TNIP-006; receivers comparing the federated vote set against the coordinator's published `votes` array can detect omissions. Voters concerned about denial SHOULD federate their votes.

**TLS termination.** Wire records transported over HTTP MUST be retrieved or delivered over TLS 1.3 or later. Plain-HTTP retrieval is non-conformant.

## 7. Implementation notes

A minimum-viable coordinator is approximately: a `ConsensusProposal` / `ConsensusVote` / `ConsensusRecord` JSON Schema validator and JCS canonicalizer; a hybrid Ed25519 / ML-DSA-65 signature verifier; a TNIP-001 AgentCard resolver to look up voter identities and to publish the coordinator's own `consensus_endpoint`; a TNIP-012 lookup for class, lifecycle state, and KYC tier checks; a TNIP-013 lookup for per-voter scope verification; an aggregator implementing at minimum `tn/consensus-rule/threshold-weighted` and `tn/consensus-rule/unanimous`; and storage for in-flight proposals, accepted votes, and produced records.

The application's vote-decision token space is opaque to the coordinator. A coordinator that operates across multiple applications MAY host parallel surfaces keyed by `consensus_endpoint` path prefix; the wire records do not care.

Implementations are encouraged to expose `ConsensusRecord` retrieval at `<consensus_endpoint>/record/<record_id>` and to surface the `proposal_hash` in HTTP response headers so that consumers caching records can detect any mismatch with the proposal text they hold.

Pre-aggregation pruning — removing votes that fail `voter_eligibility` or fail TNIP-013 scope checks — SHOULD be performed at vote acceptance time, not at aggregation time. Earlier rejection produces better voter feedback and removes the temptation to publish a `failed_eligibility` outcome that could otherwise have been a clean refusal.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- W3C. *Decentralized Identifiers (DIDs) v1.0.* W3C Recommendation, 2022.
- TNIP-001 OAN Resolver.
- TNIP-005 OAN Validation.
- TNIP-006 OAN Federation.
- TNIP-012 OAN Identity.
- TNIP-013 OAN Delegation.

### 8.2 Informative

- TNIP-010 OAN Credentials Profile.
- TNIP-011 OAN Auth (Delegated Authority).
- TNIP-017 OAN Settlement (TNZO binding).
- TNIP-019 OAN Canton Profile.
- TNIP-020 OAN EVM Profile.
- TNIP-021 OAN Solana Profile.
- OWASP. *Agentic Security Top 10.* 2026.
- NIST. *FIPS 204: Module-Lattice-Based Digital Signature Standard (ML-DSA).* 2024.
- European Union. *Regulation (EU) 2024/1689 (AI Act), Article 14 (Human oversight).*
