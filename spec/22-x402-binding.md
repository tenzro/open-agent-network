# TNIP-022: OAN x402 Micropayment Interop Binding

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`. TNIP-022 is OPTIONAL — implementations MAY conform to the rest of the OAN family without implementing this binding.

## 2. Abstract

TNIP-022 defines how OAN identity (TNIP-012) and delegation (TNIP-013) bind to the x402 HTTP 402 Payment Required protocol for agent-to-service micropayments. The binding specifies (a) the wire mapping from x402 payment requirements to OAN delegation-cap checks, (b) the session-rotation primitive — `SessionRotationProof` records that let an agent rotate its signer key across many short-lived x402 sessions without invalidating its delegation lineage, (c) the signer-side enforcement rule — caps and HITL escalation per TNIP-013 are enforced at the signer (MPC threshold / passkey authenticator / TEE enclave / HSM), not at an upstream HTTP gateway, and (d) the OAN→x402 settlement-binding shape composing with TNIP-018 (Tempo) and TNIP-020 (EVM) settlement records. TNIP-022 is OPTIONAL.

## 3. Motivation

x402 specifies the HTTP wire — a `402 Payment Required` challenge, a signed payment authorization echoed in a retry request, and a facilitator that settles the authorization on-chain. It does not specify (a) how to bind a payment to an OAN delegated agent's spending caps, (b) how to rotate a long-running agent's signer key without losing reputation lineage, or (c) where in the stack enforcement happens.

Without a binding, every implementation invents incompatible session-rotation schemes — breaking the reputation portability that TNIP-016 promises — and inevitably falls into the off-chain-only enforcement trap demonstrated by the May-2026 Grok/Bankr drain incidents. The fix is the same as in TNIP-013: enforcement on the signing path is the primary control; an HTTP gateway that "pre-validates" before calling the signer is defense-in-depth.

TNIP-022 pins the rotation wire and the enforcement boundary. Numeric caps live in the per-agent `SpendingPolicy` (TNIP-013), not in this spec. Facilitator URLs and per-endpoint price catalogs are operator concerns, not normative.

## 4. Specification

### 4.1 x402 challenge mapping

A resource server signals a paywall via the x402 `402 Payment Required` response carrying a `PAYMENT-REQUIRED` payload. The payload describes one or more acceptable payment requirements, each with at minimum:

| x402 field | Semantic | OAN binding |
|---|---|---|
| `scheme` | Wire scheme (e.g., on-chain authorization) | Pass-through. |
| `network` | Chain identifier (x402-native string form) | MUST be resolved to a CAIP-2 identifier before policy checks. |
| `maxAmountRequired` | Maximum amount the resource server will accept | Treated as the action amount for §4.2 cap checks. |
| `asset` | Asset identifier (x402-native string form) | MUST be resolved to a CAIP-19 identifier before policy checks. |
| `payTo` | Recipient address (chain-native) | MUST be resolved to a CAIP-10 identifier before policy checks. |

An OAN agent processing a 402 challenge MUST resolve `network` → CAIP-2, `asset` → CAIP-19, and `payTo` → CAIP-10, and MUST validate the resulting tuple against its current TNIP-013 `SpendingPolicy` (caps, `allowed_chains`, `allowed_targets`, `allowed_selectors` where applicable) BEFORE signing any authorization. An authorization signed without prior validation is non-conformant.

A 402 challenge that fails any policy check MUST NOT produce a signature. The agent MUST either refuse (returning a transport-level error to its caller) or escalate per §4.6.

### 4.2 Signer-side enforcement (NORMATIVE)

The cap check — per-request, rolling-window daily and monthly, asset allowlist, recipient allowlist — MUST occur inside the signing trust boundary. The signing trust boundary is the component that holds the signing material:

- An MPC threshold signer holding shares of the agent's key.
- A passkey authenticator holding the device-bound credential.
- A TEE enclave whose attested manifest pins the policy.
- A hardware security module whose policy slot pins the caps.

An upstream HTTP gateway that "pre-validates" the 402 challenge before calling the signer is defense-in-depth only. The following rules are normative:

- If the gateway approves but the signer's on-device policy rejects, the rejection wins. The agent MUST NOT proceed.
- If the gateway rejects but the signer would approve, the request MUST refuse-and-escalate per TNIP-013 §4.4. The signer MUST NOT be invoked to "override" the gateway's rejection.
- If the gateway is bypassed entirely (the agent code calls the signer directly), the signer's policy check MUST still run. A signer that exposes a "raw sign" path without policy enforcement is non-conformant for delegated-agent or autonomous-agent use.

This spec defines no numeric cap defaults — no per-request floor, no daily ceiling, no asset list. All caps live in the agent's TNIP-013 `SpendingPolicy` record. An x402 binding implementation that hardcodes numeric caps is non-conformant; an implementation that surfaces caps via the policy retrieval interface (TNIP-013 §7) is conformant.

The rule above is the load-bearing one. The May-2026 Grok/Bankr drain incidents established the failure mode: agent code that called RPC endpoints directly bypassed a TypeScript-only spending validator. The validator lived in a place the signer could route around. TNIP-022 forecloses the same failure for x402 by binding the policy check to the signing material.

### 4.3 SessionRotationProof

A long-running OAN agent (`delegated_agent` or `autonomous_agent` per TNIP-012) operates over many x402 sessions. Each session MAY use a fresh ephemeral signing key — for example, a session key derived under the agent's primary key via TNIP-013 §4.5 session rotation, or a short-lived TEE-resident key re-issued under a fresh enclave attestation.

To preserve reputation lineage (TNIP-016) and validation lineage (TNIP-005) across such rotations, the agent MUST produce a `SessionRotationProof` record at every rotation. The record's full JSON Schema is at `spec/wire/session-rotation-proof.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `agent_did` | string (DID) | MUST | The acting agent's DID. Reputation accrues to this DID, not to the signer pubkey. |
| `predecessor_session_id` | string | MUST | Identifier of the session being rotated out. SHOULD be a UUIDv4 or multibase content hash. The agent's first session has no predecessor; the first `SessionRotationProof` MUST set `predecessor_session_id` to the empty string and MUST include the `human_reattestation` field. |
| `successor_session_id` | string | MUST | Identifier of the session being rotated in. |
| `predecessor_signer_pubkey` | string | MUST | Wire-encoded public key of the predecessor signer per TNIP-012 §4.5 (classical, classical+ML-DSA-65 hybrid for records after the PQ cutover date). |
| `successor_signer_pubkey` | string | MUST | Wire-encoded public key of the successor signer. Same encoding rules as `predecessor_signer_pubkey`. |
| `rotation_kind` | string | MUST | One of `passkey_reattestation`, `guardian_reattestation`, `tee_reattestation`, `automatic` (§4.3.1). |
| `rotated_at` | string (ISO 8601 UTC) | MUST | Timestamp at which the rotation was signed. |
| `signer_signature` | object | MUST | The predecessor signer's hybrid (Ed25519 + ML-DSA-65) signature over the JCS canonicalization of this record with the `signer_signature` field removed. |
| `human_reattestation` | object | MUST-if `rotation_kind ∈ {passkey_reattestation, guardian_reattestation}` | Credential identifier per TNIP-013 §4.4 HITL — for passkey: the WebAuthn assertion identifier; for guardian: the guardian's DID and approval signature reference. |

Canonical serialization for `signer_signature` is JCS (RFC 8785). Implementations MUST use JCS; ad-hoc canonicalization MUST NOT be used.

#### 4.3.1 rotation_kind semantics

| Kind | Semantic |
|---|---|
| `passkey_reattestation` | The principal re-authenticated via FIDO (WebAuthn / caBLE) and the authenticator signed the rotation. Suitable for human-controlled delegated agents rotating session keys. |
| `guardian_reattestation` | A guardian quorum (per the guardian's recovery configuration) approved the rotation. Suitable for autonomous-class agents and for delegated agents whose principal is unavailable at rotation time. |
| `tee_reattestation` | A TEE enclave re-issued the successor key under a fresh attested manifest. Suitable for TEE-resident signers. A change in measured enclave state forces re-anchor. |
| `automatic` | Within-policy automatic rotation at a cadence permitted by the agent's TNIP-013 `session_rotation` policy. Permitted only when TNIP-013 §4.5 permits `automatic` for this subject. |

### 4.4 Reputation lineage

TNIP-016 reputation accrues to the `agent_did`, not to the signer pubkey. A successor session with a valid `SessionRotationProof` chain to the agent's last reputation-bearing session inherits the agent's reputation in full.

Verifiers MUST traverse the `SessionRotationProof` chain when scoring reputation: starting at the session that produced the current x402 authorization and walking backwards through `predecessor_session_id` until reaching either the agent's first session or a session whose reputation has been independently anchored. Any chain break — a missing predecessor record, an invalid `signer_signature`, or a `successor_signer_pubkey` that does not match the predecessor record of the next session — MUST result in reputation being treated as unbound for the current session.

A `SessionRotationProof` whose `signer_signature` does not verify against the `predecessor_signer_pubkey` MUST be rejected. A verifier that observes a rejected proof in a chain MUST treat all sessions downstream of the rejected proof as unbound.

### 4.5 OAN→x402 settlement binding

x402 ultimately settles via a facilitator on a chain. The OAN settlement-binding record is the SAME shape as TNIP-018 (Tempo) §4.2 or TNIP-020 (EVM) §4.6, just produced by the x402 facilitator instead of the agent directly. The composition is:

```jsonc
{
  // The metadata the resource server returned with the 200 OK after settlement.
  "x402_response_metadata": {
    "scheme": "<x402 scheme>",
    "network": "<x402 network>",
    "asset_caip19": "<resolved CAIP-19>",
    "resource": "https://example/the/paid/url"
  },
  // Per TNIP-018 §4.2 or TNIP-020 §4.6.
  "settlement_binding": {
    "chain_caip2": "<resolved CAIP-2>",
    "tx_hash": "0x...",
    "block_height": 0,
    "settled_at": "2026-05-01T00:00:00Z"
    /* additional fields per TNIP-018 / TNIP-020 */
  }
}
```

A relying party that consumes an x402 receipt MUST verify the `settlement_binding` against the canonical state of the chain identified by `chain_caip2`. The `x402_response_metadata` is advisory; the `settlement_binding` is the proof.

For the on-chain authorization signing format (e.g., EIP-3009-style `transferWithAuthorization` typed data on EVM), see TNIP-020 §4. This spec carries no on-chain typed-data literal — the typed-data shape is the chain profile's responsibility.

### 4.6 HITL escalation

When an x402 challenge would exceed the agent's TNIP-013 delegation caps, the signer MUST refuse-and-escalate per TNIP-013 §4.4. The `HitlEscalationRequest` envelope MUST carry x402-specific context:

| Sub-field | Required | Description |
|---|---|---|
| `x402_resource_url` | MUST | The URL whose 402 challenge triggered the escalation. |
| `requested_amount` | MUST | Decimal amount from the x402 `maxAmountRequired`, denominated in the resolved CAIP-19 asset. |
| `asset_caip19` | MUST | Resolved CAIP-19 asset identifier from the x402 `asset` field. |

These fields are additive to the TNIP-013 §4.4 `HitlEscalationRequest` schema; all TNIP-013 fields remain required.

The HTTP layer returns the original x402 `402 Payment Required` response to the caller unchanged. The spec defines no in-band signal that HITL is in progress; the agent's caller learns of the pending HITL via its own out-of-band channel with the guardian.

If the HITL exchange completes with a `HitlApproval` within the policy's `max_wait_seconds`, the agent MAY retry the 402 challenge and sign per §4.2. The signed authorization MUST carry the `HitlApproval` such that any §4.5 settlement-binding record can attach it as evidence per TNIP-005 §4.8a.

## 5. Wire format

This spec defines two records: `SessionRotationProof` and `X402PaymentRecord`. The full JSON Schemas are at:

- `spec/wire/session-rotation-proof.schema.json`
- `spec/wire/x402-payment-record.schema.json`

The schemas are normative; this section is illustrative.

### 5.1 SessionRotationProof example

```jsonc
{
  "agent_did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "predecessor_session_id": "01JFRC0K8X9VPMC0WJZ6KQ7XYZ",
  "successor_session_id": "01JG2D7P3T8XQNC0WJZ6KQ7AB1",
  // Wire-encoded per TNIP-012 §4.5 (tag 0x02 = hybrid Ed25519 + ML-DSA-65).
  "predecessor_signer_pubkey": "z6Mk...",
  "successor_signer_pubkey": "z6Mk...",
  "rotation_kind": "passkey_reattestation",
  "rotated_at": "2026-05-01T00:00:00Z",
  "human_reattestation": {
    // WebAuthn credential identifier; reference shape per TNIP-013 §4.4.
    "credential_id": "AaJzNQk6...",
    "asserted_at": "2026-05-01T00:00:00Z"
  },
  "signer_signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "verificationMethod": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-predecessor",
    "proofValue": "z3kBQ4..."
  }
}
```

### 5.2 X402PaymentRecord example

```jsonc
{
  "agent_did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  // The signed x402 authorization, opaque to this spec; encoded per the
  // chain profile's typed-data format (TNIP-020 §4 for EVM, equivalent for SVM).
  "x402_authorization": {
    "scheme": "<x402 scheme>",
    "network": "<x402 network>",
    "authorization_bytes": "0x...",
    "signature": "0x..."
  },
  "x402_response_metadata": {
    "scheme": "<x402 scheme>",
    "network": "<x402 network>",
    "asset_caip19": "eip155:8453/erc20:0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48",
    "resource": "https://example/the/paid/url"
  },
  // Per TNIP-018 §4.2 (Tempo) or TNIP-020 §4.6 (EVM).
  "settlement_binding": {
    "chain_caip2": "eip155:8453",
    "tx_hash": "0x7f0bd0...",
    "block_height": 0,
    "settled_at": "2026-05-01T00:00:00Z"
  },
  // Optional. Present when the action required HITL per §4.6.
  "hitl_approval_ref": "urn:tn:hitl:01JG2D7P3T8XQNC0WJZ6KQ7AB1"
}
```

## 6. Security considerations

**Replay.** x402 carries its own nonce and `validBefore` window; those remain normative for the wire. OAN-side dedup uses `settlement_binding.tx_hash` as the unique identifier; a relying party that consumes a `X402PaymentRecord` MUST refuse a record whose `tx_hash` it has previously settled. Cross-chain replay is prevented by the `chain_caip2` field in the signed binding.

**Facilitator trust.** The x402 facilitator settles on-chain; TNIP-022 carries no implicit trust in the facilitator. The proof that settlement occurred is the on-chain `tx_hash` in `settlement_binding`, verifiable against the chain's canonical state. A relying party that accepts a `X402PaymentRecord` without verifying the settlement against the chain is non-conformant. A facilitator that returns a `200 OK` without an actual chain settlement is a failed facilitator; the relying party's check, not the facilitator's word, is the truth.

**Session rotation forgery.** An attacker forges a `SessionRotationProof` claiming to rotate the agent's signer to an attacker-controlled key. Mitigation: `signer_signature` MUST be a hybrid Ed25519 + ML-DSA-65 signature by the predecessor key; verifiers MUST verify both legs per TNIP-012 §4.5. A chain whose first link is forged is rejected at §4.4's chain traversal.

**Rotation downgrade.** An attacker, having compromised an `automatic`-rotation session, attempts to extend control by introducing an `automatic` successor after a high-assurance `passkey_reattestation` predecessor. Mitigation: a `SessionRotationProof` whose predecessor session was anchored by `passkey_reattestation`, `guardian_reattestation`, or `tee_reattestation` MUST NOT rotate to an `automatic` successor without a fresh high-assurance re-attestation. A verifier that observes a high-assurance → `automatic` transition without a re-anchoring proof MUST treat the successor session as unbound for reputation purposes. Implementations MUST reject the rotation at the signer (the rotation is non-conformant) rather than only flag it at the verifier.

**Off-chain bypass.** The May-2026 incident category: a TypeScript-layer policy check that the signer can route around. Mitigation: §4.2 makes off-chain policy advisory and binds enforcement to the signing material. The signer's policy slot — MPC threshold policy, passkey credential policy, TEE manifest, HSM policy — is the only authoritative check. An implementation that exposes a "raw sign" path is non-conformant for delegated-agent or autonomous-agent use.

**Successor key custody.** A successor signer pubkey is generated but its private material is not yet under appropriate custody at rotation time. Mitigation: the rotation MUST NOT be signed until the successor signer has acknowledged custody (e.g., a TEE rotation produces a fresh attestation that the verifier checks at chain traversal; a passkey rotation produces a WebAuthn assertion that pins the new credential). The chain integrity check at §4.4 — successor pubkey matches the predecessor entry of the next session — closes the gap structurally.

**TLS termination.** `SessionRotationProof` and `X402PaymentRecord` records transported over HTTP MUST be retrieved or delivered over TLS 1.3 or later. The x402 authorization round-trip itself is governed by x402's own transport requirements.

## 7. Implementation notes

Numeric cap defaults belong in per-agent `SpendingPolicy` records (TNIP-013), not in this spec. An implementation that ships with hardcoded per-request or daily ceilings is non-conformant; an implementation that surfaces caps via the TNIP-013 policy retrieval interface and re-checks them at the signer is conformant.

x402 facilitator URLs and the catalog of priced endpoints offered by a provider are operator concerns. This spec defines no facilitator endpoint, no canonical paywall URL shape, and no per-resource pricing table. Providers MAY structure their priced endpoints as they wish; consumers MAY discover them via AgentCard (TNIP-001) `payments[]` entries pointing at `x402` as the protocol token.

A minimum-viable OAN x402 consumer is approximately:

- A `PAYMENT-REQUIRED` parser that resolves x402-native chain and asset tokens to CAIP-2 / CAIP-19 / CAIP-10.
- A signer-side policy check that consults the agent's TNIP-013 `SpendingPolicy` and refuses the sign on any violation.
- A `SessionRotationProof` producer that emits a record at every signer-key rotation, signed by the predecessor key.
- A `X402PaymentRecord` builder that wraps the signed x402 authorization, the response metadata, and the TNIP-018 / TNIP-020 settlement binding.
- A HITL escalation surface that adds the x402-specific fields per §4.6 to the TNIP-013 §4.4 envelope.

A minimum-viable OAN x402 provider is approximately:

- Standard x402 server behavior (issuing `402 Payment Required` and verifying authorizations via the chosen facilitator).
- A post-settlement step that produces a TNIP-018 or TNIP-020 settlement-binding record and returns it (or a pointer to it) with the `200 OK`.
- Optional: a reputation hook that consumes the consumer's `SessionRotationProof` chain (TNIP-016) and weights pricing or rate-limiting accordingly.

A `SessionRotationProof` retrieval interface at `/.well-known/tn/session-rotation-proof/<successor_session_id>` is RECOMMENDED so verifiers can resolve the chain without out-of-band negotiation.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- CAIP. *CAIP-2: Blockchain ID Specification.*
- CAIP. *CAIP-19: Asset Type and Asset ID Specification.*
- TNIP-005 OAN Validation.
- TNIP-012 OAN Identity.
- TNIP-013 OAN Delegation.
- TNIP-016 OAN Reputation.
- TNIP-018 OAN Tempo Profile.
- TNIP-020 OAN EVM Profile.
- *x402 Protocol Specification.*

### 8.2 Informative

- OWASP. *Agentic Security Top 10.* 2026.
- TNIP-001 OAN Resolver.
- TNIP-019 OAN Canton Profile.
- TNIP-021 OAN Solana Profile.
- NIST. *FIPS 204: Module-Lattice-Based Digital Signature Standard (ML-DSA).* 2024.
