# TNIP-019: OAN Canton Settlement Interop Binding

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`. TNIP-019 is OPTIONAL.

## 2. Abstract

TNIP-019 defines how OAN records translate to Canton Network settlement, with privacy-preserving multi-party DvP and CIP-56 tokenized assets. Canton's sub-transaction privacy — only the stakeholders of a contract learn its data — makes it the natural binding for enterprise agent commerce that requires legal-entity-level confidentiality. The canonical settlement substrate for OAN is TNZO per TNIP-017; TNIP-019 is an OPTIONAL interop binding for Canton-denominated value flows.

TNIP-019 specifies (a) the Canton synchronizer and party identifier mapping into OAN identifiers per TNIP-012, (b) the OAN→Canton settlement-binding wire shape, (c) a normative DAML template surface (`OanAgentIdentity` + `OanAgentDelegation`) that mirrors the TNIP-012 identity model and TNIP-013 delegation model, (d) the HITL escalation surface of TNIP-013 §4.4 mapped onto DAML choices (`Suspend_Agent` / `Resume_Agent` / `Archive_Agent` for lifecycle; `RequestHumanReview` / `ApproveHumanReview` for over-cap actions), and (e) the CIP-56 asset reference scheme for Canton-denominated OAN receipts. The wire records are JCS-canonicalized so off-Canton verifiers can validate without operating a participant node.

## 3. Motivation

Enterprise counterparties — banks, custodians, asset managers, trade-settlement utilities — require Canton-grade privacy and finality for agent-mediated settlement. Public chains expose every settlement to anyone with an RPC endpoint; this is incompatible with legal-entity confidentiality obligations under banking secrecy, MiFID II, and equivalent regimes. Canton's sub-transaction privacy model addresses this directly: contract data is visible only to signatories and explicit observers.

Without a normative binding, every OAN ↔ Canton integration invents its own DAML templates, party-mapping conventions, and HITL hook semantics. The result is a fractured ecosystem in which an agent's reputation, delegation, and receipts on one Canton-integrated platform do not validate on another. Relying parties on the OAN substrate cannot consume Canton-denominated receipts uniformly. Guardian-quorum HITL flows reinvent themselves per implementation and diverge on the wire.

TNIP-019 pins the DAML template surface, the wire envelope, and the HITL hook so that any Canton-native participant can interoperate with any OAN-native participant. The canonical record remains the OAN-substrate `IdentityRecord` and `SpendingPolicy`; the DAML contracts are the Canton-side mirror with normative-equivalent enforcement at consensus time.

## 4. Specification

### 4.1 Canton identifier mapping

Canton parties are identified by strings of the shape `<displayName>::<fingerprint>`, where `fingerprint` is a cryptographic hash of the party's namespace topology. TNIP-019 maps a Canton party to a `did:tn:` identifier via the normative `OanAgentIdentity` DAML template (§4.3), which binds the tuple `{ did, controllerParty, agentCardHash }` on the Canton ledger.

| OAN concept | Canton concept | Notes |
|---|---|---|
| Region / domain of settlement | Synchronizer | One synchronizer per logical OAN region. The synchronizer ID is a deployment parameter per §7. |
| Identity per TNIP-012 | `Party` + `OanAgentIdentity` contract | The contract binds `did` ↔ `Party` and carries the agent's classification. |
| Delegation per TNIP-013 | `OanAgentDelegation` contract | Signatories are `delegating_party` and `delegate_party`. |
| TNIP-017 settlement record | `CantonSettlementBinding` wire envelope (§4.2) | Carries the Canton update ID and offset; consumable by off-Canton verifiers. |

The Canton synchronizer ID MUST be pinned per OAN region. A relying party that observes two `CantonSettlementBinding` records purporting to settle the same OAN action against different synchronizer IDs MUST refuse to accept the discrepancy and SHOULD surface a `synchronizer_mismatch` error.

### 4.2 OAN→Canton settlement binding

A `CantonSettlementBinding` is the wire envelope that links an OAN action to its Canton settlement. It mirrors the TNIP-017 §4.6 settlement-record shape; the `chain` field discriminates the substrate.

| Field | Type | Required | Description |
|---|---|---|---|
| `chain` | string | MUST | `canton:<synchronizer_id>` (CAIP-2 shape). |
| `update_id` | string | MUST | Canton update identifier (canonical Canton transaction ID under JSON Ledger API v2). |
| `offset` | string | MUST | Canton ledger offset at which the update was committed. |
| `amount` | string (decimal integer) | MUST | Smallest-unit integer string per TNIP-017 §4.1. Floats MUST NOT be used. |
| `currency` | string (CAIP-19) | MUST | Asset identifier, typically `canton:<synchronizer_id>/cip56:<instrumentId>` (§4.6). |
| `binding_signature` | object | MUST | Detached signature by the OAN-side party over the JCS canonicalization of this record with `binding_signature` removed. |

Canonical serialization for signing is JCS (RFC 8785). Implementations MUST use JCS; ad-hoc canonicalization MUST NOT be used. Hybrid signatures per TNIP-012 §4.5 are normative for records issued after the PQ cutover date.

### 4.3 The OanAgentIdentity DAML template

`OanAgentIdentity` mirrors the TNIP-012 `IdentityRecord` on the Canton ledger. The template's normative surface is specified here; reference DAML source is at `spec/wire/canton-templates.daml`.

| Element | Value |
|---|---|
| Signatories | `controllerParty` only. The template is privacy-preserving by default; counterparties join the contract via choice acceptance, not as default observers. |
| Observers | None at creation. Implementations MAY add observers per their disclosure model, but MUST NOT broadcast `OanAgentIdentity` to non-stakeholders. |
| Field `did` | The OAN DID per TNIP-012. SHOULD use `did:tn:`. |
| Field `agentCardHash` | Multibase-encoded SHA-256 of the JCS canonicalization of the bound AgentCard per TNIP-001. Integrity-binds the off-Canton AgentCard to the on-Canton record. |
| Field `classification` | One of `human`, `delegated_agent`, `autonomous_agent` per TNIP-012 §4.1. Other values MUST be rejected at choice exercise. |

Choices on `OanAgentIdentity` are constrained to lifecycle transitions:

| Choice | Controller | Pre-condition | Post-condition |
|---|---|---|---|
| `Suspend_Agent` | `controllerParty` | Contract is in `active` state. | Contract is in `frozen` state per TNIP-012 §4.6. |
| `Resume_Agent` | `controllerParty` | Contract is in `frozen` state. | Contract is in `active` state. |
| `Archive_Agent` | `controllerParty` | Any state. | Contract is consumed; equivalent to TNIP-012 §4.6 `revoked → archived` transition. |

Lifecycle transitions on the DAML contract MUST mirror the TNIP-012 §4.6 state machine. A relying party that observes a `Resume_Agent` exercise from a state other than `frozen` MUST treat the resulting contract as non-conformant.

### 4.4 The OanAgentDelegation DAML template

`OanAgentDelegation` mirrors the TNIP-013 `SpendingPolicy` on the Canton ledger.

| Element | Value |
|---|---|
| Signatories | `delegating_party`, `delegate_party`. Both MUST sign creation. |
| Observers | None at creation. |
| Field `policy_id` | Identifier matching the off-Canton `SpendingPolicy.policy_id` per TNIP-013 §4.1. |
| Field `asset_caps` | `Map Text Text` keyed by CAIP-19 asset identifier; values are smallest-unit integer strings per TNIP-017 §4.1. Multiple denominations MAY appear as separate map entries. |
| Field `daily_amount`, `monthly_amount` | Same `Map Text Text` shape as `asset_caps`. |
| Field `allowed_synchronizers` | `[Text]` of synchronizer IDs on which the delegate MAY act. Empty list means "no synchronizers"; absent field is a schema violation. |
| Field `hitl_threshold` | `Map Text Text` of per-asset HITL escalation thresholds. Mirrors TNIP-013 §4.4 `hitl_escalation.above_amount`. |
| Field `expires_at` | ISO 8601 UTC. |

Choices on `OanAgentDelegation`:

| Choice | Controller | Effect |
|---|---|---|
| `ExerciseAction` | `delegate_party` | Submits a proposed action with `action_hash`, `target_party`, `amount`, `currency`. Succeeds iff under caps and the action's chain is in `allowed_synchronizers`. If over the cap, MUST be replaced by `RequestHumanReview` per §4.5. |
| `RequestHumanReview` | `delegate_party` | Creates a `HitlEscalationRequest` contract (§4.5) carrying `action_hash`, `delegation_contract_id`, and `proposed_amount`. Required path for over-cap actions. |
| `ApproveHumanReview` | `delegating_party` | Approves a pending `HitlEscalationRequest`. Permits a single subsequent `ExerciseAction` matching `action_hash`. |
| `Suspend_Delegation` | `delegating_party` | Mirrors TNIP-013 §4.9 `frozen` state. Subsequent `ExerciseAction` MUST be rejected by the DAML executor. |
| `Resume_Delegation` | `delegating_party` | Returns to `active` state. |
| `Revoke_Delegation` | `delegating_party` | Consumes the contract. Mirrors TNIP-013 §4.9 `revoked` terminal state. |

The DAML executor MUST enforce the cap check inside `ExerciseAction`. An implementation that admits an over-cap `ExerciseAction` without a matching `ApproveHumanReview` is non-conformant.

### 4.5 HITL escalation on DAML choice

When `ExerciseAction` would exceed the binding cap in `asset_caps`, `daily_amount`, `monthly_amount`, or the `hitl_threshold`, the choice MUST be replaced by `RequestHumanReview`. The request produces a separate `HitlEscalationRequest` contract whose payload mirrors the TNIP-013 §4.4 `HitlEscalationRequest` wire record:

| Field | Source |
|---|---|
| `action_hash` | SHA-256 over the JCS canonicalization of `{delegate_did, target_party, amount, currency, requested_at, chain}` per TNIP-013 §4.4. |
| `delegation_contract_id` | Canton contract identifier of the binding `OanAgentDelegation`. |
| `proposed_amount` | Decimal amount the action would settle. |
| `currency` | CAIP-19 asset identifier. |
| `requested_at` | ISO 8601 UTC. |
| `deadline_at` | `requested_at + max_wait_seconds` per TNIP-013 §4.4. |

Approval is the separate `ApproveHumanReview` choice exercised by `controllerParty` on the `HitlEscalationRequest` contract. The approval permits one subsequent `ExerciseAction` whose `action_hash` matches; it MUST NOT raise the persistent caps on the `OanAgentDelegation` and MUST NOT carry over to subsequent actions.

If `deadline_at` passes without approval, the `HitlEscalationRequest` is treated as denied. The DAML executor MUST reject `ExerciseAction` with a matching `action_hash` after `deadline_at`.

### 4.6 CIP-56 asset reference

Canton-denominated OAN amounts use the CIP-56 tokenized-asset standard. CIP-56 instruments are referenced by CAIP-19:

```
canton:<synchronizer_id>/cip56:<instrumentId>
```

The `<instrumentId>` is the CIP-56-canonical instrument identifier. All amounts in `CantonSettlementBinding` and `OanAgentDelegation` MUST be smallest-unit integer strings per TNIP-017 §4.1. CIP-56-defined sub-unit precision is the instrument-issuer's choice and is out of scope for this spec.

A relying party that observes a `CantonSettlementBinding` whose `currency` is a non-CIP-56 Canton asset (e.g., a Canton-native fungible token outside the CIP-56 instrument registry) MAY accept the binding but SHOULD surface a `non_cip56_asset` informational signal and apply its own trust rules.

## 5. Wire format

Two JCS-canonicalizable JSON records are normative on the wire: `CantonSettlementBinding` and the JSON projections of `OanAgentIdentity` and `OanAgentDelegation`. The JSON Schemas are at:

- `spec/wire/canton-settlement-binding.schema.json`
- `spec/wire/oan-agent-identity.schema.json`
- `spec/wire/oan-agent-delegation.schema.json`

A reference DAML source file accompanying these schemas is at `spec/wire/canton-templates.daml`. The DAML source is illustrative; the normative surface is the choice signatures, controllers, and pre/post-conditions in §4.3 and §4.4.

The schemas are normative; the following are illustrative.

```json
{
  /* CantonSettlementBinding */
  "chain": "canton:da-mainnet-sync-1",
  "update_id": "1220ab34cd56...canton-update-id",
  "offset": "000000000000004b1a",
  "amount": "100000000",
  "currency": "canton:da-mainnet-sync-1/cip56:usd.acme-bank.v0",
  "binding_signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "verificationMethod": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1",
    "proofValue": "z4kBQ4..."
  }
}
```

```json
{
  /* OanAgentIdentity projection */
  "did": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d",
  "controllerParty": "alice-trading-desk::1220abc...",
  "agentCardHash": "z6MkfA9...",
  "classification": "delegated_agent",
  "lifecycle_state": "active"
}
```

```json
{
  /* OanAgentDelegation projection */
  "policy_id": "01JFRC0K8X9VPMC0WJZ6KQ7XYZ",
  "delegating_party": "alice-trading-desk::1220abc...",
  "delegate_party": "alice-trading-agent-7::1220def...",
  "asset_caps": {
    "canton:da-mainnet-sync-1/cip56:usd.acme-bank.v0": "5000000000"
  },
  "daily_amount": {
    "canton:da-mainnet-sync-1/cip56:usd.acme-bank.v0": "50000000000"
  },
  "monthly_amount": {
    "canton:da-mainnet-sync-1/cip56:usd.acme-bank.v0": "500000000000"
  },
  "allowed_synchronizers": ["da-mainnet-sync-1"],
  "hitl_threshold": {
    "canton:da-mainnet-sync-1/cip56:usd.acme-bank.v0": "2500000000"
  },
  "expires_at": "2026-08-01T00:00:00Z"
}
```

## 6. Security considerations

**Privacy boundary.** Canton's sub-transaction privacy model is the foundation of the binding. Implementations MUST NOT broadcast `OanAgentDelegation` contracts to parties outside `delegating_party`, `delegate_party`, and explicitly added observers. Leaking delegation contracts via off-Canton mirrors, public dashboards, or unauthenticated query endpoints defeats the binding's privacy guarantee and is non-conformant.

**Fingerprint collision.** Canton party identifiers carry a cryptographic fingerprint. Implementations MUST use the full cryptographic fingerprint as published by the Canton participant node; truncating the fingerprint to a prefix for display purposes is acceptable in operator tooling but the on-the-wire `Party` string MUST be the full form. Two parties whose fingerprints collide under truncation MUST NOT be conflated.

**Synchronizer pinning.** Each OAN region binds to exactly one Canton synchronizer per deployment. A relying party MUST verify that the `chain` field of a `CantonSettlementBinding` matches the synchronizer ID associated with the asserted region. Cross-synchronizer reuse of an `update_id` is undefined and MUST be treated as a `synchronizer_mismatch` error.

**Choice replay.** Canton's JSON Ledger API command deduplication is normative for this binding. Implementations submitting choices MUST set a fresh `commandId` per submission. A duplicate `commandId` returning a deduplication response MUST be treated as a no-op, not as a successful re-execution.

**HITL bypass.** The DAML executor MUST reject any `ExerciseAction` that exceeds the caps in `OanAgentDelegation` without a matching `ApproveHumanReview`. Implementations that route over-cap actions through an off-Canton "pre-approval" path that the DAML executor does not see are non-conformant. The DAML choice is the primary control surface; off-Canton pre-validation is defense-in-depth only, mirroring the signer-side enforcement requirement of TNIP-013 §4.2.

**Cascading lifecycle.** A revocation of the `controllerParty`'s OAN identity per TNIP-012 §4.7 MUST cascade to all `OanAgentIdentity` and `OanAgentDelegation` contracts under that controller. Implementations MUST exercise `Archive_Agent` and `Revoke_Delegation` on the affected contracts within the cascade-bound time of TNIP-012 §4.7 (60 seconds RECOMMENDED).

**TLS termination.** `CantonSettlementBinding` and JSON projections of the DAML contracts transported over HTTP MUST be retrieved over TLS 1.3 or later.

## 7. Implementation notes

Synchronizer ID, CIP-56 instrument IDs, and OAN template package IDs are deployment parameters declared per-implementation. The Canton synchronizer URL, the OAuth flow that issues participant-node access tokens, the deduplication window, and the choice-execution latency budget are all operator-side concerns and out of scope for this binding.

A minimum-viable participant of the TNIP-019 binding ships: (a) a JSON Ledger API client for the operator's chosen Canton version, (b) DAML packages implementing `OanAgentIdentity` and `OanAgentDelegation` per §4.3 and §4.4, (c) a `CantonSettlementBinding` producer that signs the wire envelope under the operator's `did:tn:` identity, and (d) a consumer that verifies bindings against the published JSON Schemas.

Implementations MAY mirror Canton contract state into a relational store for query convenience; the on-Canton contract is authoritative when the two disagree.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- ChainAgnostic. *CAIP-2: Blockchain ID Specification.*
- ChainAgnostic. *CAIP-19: Asset Type and Asset ID Specification.*
- TNIP-005 OAN Validation.
- TNIP-012 OAN Identity.
- TNIP-013 OAN Delegation.
- TNIP-017 OAN Settlement (TNZO binding).

### 8.2 Informative

- Digital Asset. *Canton Network protocol documentation.*
- Canton Foundation. *CIP-56: Canton Tokenized Asset Standard.*
- Digital Asset. *DAML 3.x language reference.*
- TNIP-001 OAN Resolver.
- TNIP-006 OAN Federation.
- TNIP-020 OAN EVM Profile.
- TNIP-021 OAN Solana Profile.
- OWASP. *Agentic Security Top 10.* 2026.
- NIST. *FIPS 204: Module-Lattice-Based Digital Signature Standard (ML-DSA).* 2024.
