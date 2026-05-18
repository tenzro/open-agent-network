# TNIP-018: OAN Tempo Settlement Interop Binding

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

OAN Tempo Settlement Interop Binding specifies how Open Agent Network canonical records — knowledge claims, marketplace receipts, consensus records, delegation actions, and validation records — translate to settlement on the Tempo network when an implementation chooses Tempo as the rail. Tempo is an EVM-compatible chain providing low-latency stablecoin (TIP-20) rails. TNIP-018 defines (a) the Tempo asset identifier mapping under CAIP-2 / CAIP-19, (b) the shape of an OAN→Tempo settlement-binding record consistent with TNIP-017 §4.6, (c) the Machine Payments Protocol (MPP) session-and-voucher wire records for streaming micropayments, (d) the integration of TNIP-013 §4.4 human-in-the-loop escalation into voucher signing for amounts that exceed delegation caps, and (e) currency-conversion attestation requirements when an OAN record priced in TNZO is settled in a stablecoin on Tempo.

TNIP-018 is OPTIONAL. Tempo is not the canonical settlement substrate; TNIP-017 (TNZO on the OAN substrate) is. TNIP-018 specifies the wire interop so that implementations that elect Tempo settlement produce receipts other implementations can verify.

## 3. Motivation

Some OAN agents settle in TIP-20 USDC on Tempo rather than in TNZO on the OAN substrate. The typical case is cross-organization or cross-jurisdiction commerce in which the counterparty prefers a regulated-stablecoin denomination, or a micropayment use case in which a streaming session amortizes settlement cost across thousands of off-chain vouchers.

Without a normative binding, every implementation that wires Tempo invents its own session shape, its own voucher signature preimage, its own HITL escalation semantics, and its own currency-conversion attestation. The receipts are mutually unverifiable across vendors. The HITL escalation surface — the only protocol-level mitigation for excessive-agency failure modes in streaming payments — drifts.

TNIP-018 pins the wire records and the escalation hook. The Tempo chain identifier, USDC contract address, and the MPP session-router contract address are deployment parameters declared per-implementation, not hard-coded in the spec; the wire records, signatures, and HITL flow are normative.

## 4. Specification

### 4.1 Tempo CAIP identifiers

The Tempo chain is identified under CAIP-2 as:

```
eip155:<tempo_chain_id>
```

`<tempo_chain_id>` is the EVM chain identifier of the Tempo deployment. The value is a deployment parameter; this spec does not enumerate it. Implementations MUST declare their target `tempo_chain_id` in the binding manifest published alongside their AgentCard (per TNIP-001).

TIP-20 USDC on Tempo is identified under CAIP-19 as:

```
eip155:<tempo_chain_id>/erc20:<usdc_contract_address>
```

`<usdc_contract_address>` is the hex address of the canonical USDC TIP-20 contract on the chosen Tempo deployment. Implementations MUST verify the contract address against the deployment's published contract registry before treating a CAIP-19 string as the USDC asset.

A receipt that carries an `eip155:<tempo_chain_id>` chain identifier whose `tempo_chain_id` does not match the verifier's configured deployment MUST be refused. A receipt that carries a CAIP-19 string whose contract does not match the configured USDC contract MUST be refused. Chain confusion is a security-critical failure (§6).

### 4.2 Tempo settlement binding

When an OAN record is settled on Tempo, the settlement leg follows the TNIP-017 §4.6 shape with the chain field discriminating on Tempo:

| Field | Type | Required | Description |
|---|---|---|---|
| `chain` | string (CAIP-2) | MUST | `eip155:<tempo_chain_id>`. |
| `tx_hash` | string | MUST | `0x`-prefixed Tempo transaction hash. |
| `block_height` | integer | MUST | Tempo block height at which `tx_hash` was included. |
| `amount` | string | MUST | Settled amount expressed in the smallest unit of `currency` (integer-as-string). |
| `currency` | string (CAIP-19) | MUST | Asset identifier per §4.1. |
| `settled_at` | string (ISO 8601 UTC) | MUST | Block timestamp of inclusion. |

The shape is identical to TNIP-017 §4.6; only the `chain` value distinguishes a Tempo-rail settlement from an OAN-substrate settlement. A relying party MUST inspect `chain` before deciding which canonical-record schema to apply.

A settlement binding embedded in a TNIP-015 `MarketplaceReceipt` MUST appear in the receipt's `settlement` object and MUST match the `MarketplaceQuote`'s declared `payment_protocol` token (`tempo` for this binding).

### 4.3 MPP session

A `MppSession` is a signed wire record opening a streaming micropayment window between a payer and a payee. The full JSON Schema is at `spec/wire/mpp-session.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `session_id` | string | MUST | UUIDv4 or multibase-encoded content hash. Stable identifier for this session. |
| `payer_did` | string (DID) | MUST | Payer's DID per TNIP-012. The payer's `IdentityRecord` MUST be resolvable and `lifecycle_state` MUST be `active` at session open time. |
| `payee_did` | string (DID) | MUST | Payee's DID per TNIP-012. |
| `asset` | string (CAIP-19) | MUST | Settlement asset per §4.1. All vouchers under this session settle in this single asset. |
| `max_total` | string | MUST | Cumulative ceiling for the session, in the smallest unit of `asset` (integer-as-string). |
| `max_per_voucher` | string | MUST | Per-voucher ceiling in the smallest unit of `asset` (integer-as-string). |
| `validity_window` | object | MUST | Time bounds (§4.3.1). |
| `opened_at_block` | integer | MUST | Tempo block height at which the on-chain escrow open transaction was included. |
| `closed_at_block` | integer | MAY | Tempo block height at which the on-chain close transaction was included. Absent until close. Once present, the session is terminal. |
| `signer_did` | string (DID) | MUST | DID whose signature authorizes vouchers under this session. For `delegated_agent` payers, the signer MUST be the agent's policy-enforcing signing material per TNIP-013 §4.1.3. |
| `signature` | object | MUST | Detached signature by the payer over the JCS canonicalization of this record with `signature` removed. |

Canonical serialization for signing is JCS (RFC 8785). Hybrid signatures (Ed25519 + ML-DSA-65) per TNIP-012 §4.5 are normative for sessions issued after the PQ cutover date.

#### 4.3.1 Validity window

| Sub-field | Required | Description |
|---|---|---|
| `not_before` | MUST | ISO 8601 UTC timestamp. Vouchers signed before this timestamp MUST be refused. |
| `not_after` | MUST | ISO 8601 UTC timestamp. Vouchers signed after this timestamp MUST be refused. The session MUST be settled or refunded after this time. |

A `session_id` MUST NOT be re-used after `not_after`. A second session opened under the same `session_id` is a wire-level violation; verifiers MUST refuse.

### 4.4 MPP voucher

An `MppVoucher` is an off-chain monotonically-increasing payment authorization under an open `MppSession`. The full JSON Schema is at `spec/wire/mpp-voucher.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `session_id` | string | MUST | The `session_id` of the open session this voucher draws from. |
| `sequence` | integer (uint64) | MUST | Per-session monotonic sequence number. The first voucher MUST have `sequence=1`. Each subsequent voucher MUST have a strictly greater `sequence` than the previous voucher under the same session. |
| `cumulative_amount` | string | MUST | Cumulative authorized amount through this voucher, in the smallest unit of the session's `asset` (integer-as-string). MUST strictly increase across vouchers. MUST NOT exceed `MppSession.max_total`. The single-voucher delta (`cumulative_amount - prior cumulative_amount`) MUST NOT exceed `MppSession.max_per_voucher`. |
| `nonce` | string | MUST | Base64url 16-byte randomness. Voucher uniqueness check. |
| `signer_did` | string (DID) | MUST | MUST equal `MppSession.signer_did`. |
| `hitl_approval_ref` | string (URI) | MUST-if cumulative authorization triggers HITL per §4.5 | URI of the TNIP-013 `HitlApproval` envelope that authorized this voucher. |
| `signature` | object | MUST | Detached signature by the signer over the JCS canonicalization of this record with `signature` removed. |

Vouchers are exchanged off-chain. Settlement is the highest-`sequence` voucher posted on-chain at session close. The payee MUST retain the full voucher history under a session in case of dispute; the latest voucher is sufficient for settlement, but the trace is required for audit.

A voucher whose `sequence` is not strictly greater than the prior voucher under the same session MUST be refused. A voucher whose `cumulative_amount` is not strictly greater than the prior voucher's MUST be refused. A voucher whose `cumulative_amount` exceeds `max_total` MUST be refused. A voucher whose single-voucher delta exceeds `max_per_voucher` MUST be refused.

### 4.5 HITL escalation on voucher

When the act of signing a voucher would cause `cumulative_amount` to exceed the payer's TNIP-013 `SpendingPolicy` cap applicable to the session asset, the signer MUST refuse-and-escalate per TNIP-013 §4.4 before producing the voucher signature.

The escalation flow is normative-equivalent to TNIP-013 §4.4 with the following voucher-specific bindings on the `HitlEscalationRequest`:

| Field | Required | Description |
|---|---|---|
| `voucher_hash` | MUST | SHA-256 hash of the JCS canonicalization of the proposed voucher with `signature` and `hitl_approval_ref` removed. |
| `session_id` | MUST | Echoed from the proposed voucher. |
| `proposed_cumulative_amount` | MUST | The `cumulative_amount` the voucher would authorize. Denomination matches `MppSession.asset`. |
| `target` | MUST | `payee_did` from the session. |
| `chain` | MUST | `eip155:<tempo_chain_id>` per §4.1. |

The guardian's resulting `HitlApproval` MUST bind the same `voucher_hash` (echoed in `action_hash` per TNIP-013 §4.4). The signer MUST attach the `HitlApproval` URI to the voucher's `hitl_approval_ref` before signing.

A signer that issues a voucher exceeding policy caps without a matching `HitlApproval` is non-conformant. A payee that accepts such a voucher is non-conformant. A relying party verifying a settlement under §4.2 SHOULD resolve `hitl_approval_ref` for any voucher whose single-voucher delta or cumulative authorization crosses the payer's published policy threshold.

### 4.6 Currency-conversion attestation

When an OAN record was priced in TNZO per TNIP-017 §4.3 but is being settled on Tempo in a stablecoin (USDC or other TIP-20), the receipt MUST carry a `conversion_attestation` object:

| Sub-field | Required | Description |
|---|---|---|
| `source_asset` | MUST | CAIP-19 identifier of the priced asset (typically the TNZO native asset). |
| `target_asset` | MUST | CAIP-19 identifier of the settled asset (typically USDC on Tempo per §4.1). |
| `rate` | MUST | Decimal string. The conversion factor such that `target_amount = source_amount × rate`. |
| `rate_source_did` | MUST | DID of the rate-source party. The DID's `IdentityRecord` MUST be resolvable. Implementations MAY use any rate source they recognize; the DID makes the choice auditable. |
| `rate_observed_at_block` | integer | MUST | Tempo block height at which the rate was observed. |

The protocol does not designate a canonical rate source. A relying party MAY accept or refuse settlement based on the trustworthiness of the named `rate_source_did`. A relying party that requires a specific rate-source trust list MUST document its requirements out-of-band; the protocol does not enforce a rate-source registry.

A receipt that settles a TNZO-priced record on Tempo without a `conversion_attestation` is non-conformant. A receipt whose `rate` does not reconcile `source_amount × rate` to `amount` within an implementation-defined tolerance MAY be refused by the relying party.

### 4.7 Composition with TNIP-017

TNIP-017 carries the TNZO base. A receipt whose settlement leg is on the OAN substrate uses TNIP-017's `chain="tenzro:mainnet"`. A receipt whose settlement leg is on Tempo uses TNIP-018's `chain="eip155:<tempo_chain_id>"`. The two are mutually exclusive within a single settlement leg.

A multi-leg settlement (e.g., a buyer pays in TNZO on the OAN substrate and the seller forwards a portion to a sub-payee in USDC on Tempo) is expressed as two distinct receipts, each conformant to its respective settlement TNIP. The protocol does not define an atomic cross-rail settlement primitive.

### 4.8 Composition with TNIP-013

The payer's signing material MUST be policy-enforcing per TNIP-013 §4.1.3. For `delegated_agent` payers, the on-chain validator module installed on the payer's smart account on Tempo MUST be referenced in the payer's `SpendingPolicy.validator_module_refs` for `chain == eip155:<tempo_chain_id>`. A session opened from a delegated-agent account without an installed validator module on Tempo MUST be refused by the payee.

For `autonomous_agent` payers, the guardian's standing policy applies per TNIP-013 §4.6. The guardian-binding cascade per TNIP-012 §4.7 applies to all open sessions; revocation of the guardian DID MUST close all sessions under the autonomous agent and trigger settlement at the highest-sequence voucher within the cascade-bound window.

### 4.9 Composition with TNIP-015

When a `MarketplaceQuote` declares `payment_protocol="tempo"`, the resulting `MarketplaceReceipt.settlement` object MUST conform to §4.2. If the quote spans multiple billing events under a session (a streaming inference invocation, a long-running compute job billed per unit), the receipt MAY reference an `MppSession` by `session_id` and bind the settlement leg to the close transaction of that session.

## 5. Wire format

The `MppSession`, `MppVoucher`, and Tempo settlement binding JSON Schemas are at:

- `spec/wire/mpp-session.schema.json`
- `spec/wire/mpp-voucher.schema.json`
- `spec/wire/tempo-settlement-binding.schema.json`

The schemas are normative; this section is illustrative.

**MppSession:**

```json
{
  "session_id": "0190f3a4-c8b7-7e2d-9c1f-4b2a8d5e7f9c",
  "payer_did": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d",
  "payee_did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "asset": "eip155:<tempo_chain_id>/erc20:<usdc_contract>",
  /* max_total: 5 USDC denominated in TIP-20 smallest units (6 decimals) */
  "max_total": "5000000",
  /* max_per_voucher: 0.10 USDC */
  "max_per_voucher": "100000",
  "validity_window": {
    "not_before": "2026-05-18T00:00:00Z",
    "not_after":  "2026-05-19T00:00:00Z"
  },
  "opened_at_block": 18472301,
  "signer_did": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d",
  "signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "verificationMethod": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d#key-1",
    "proofValue": "z4kBQ4..."
  }
}
```

**MppVoucher:**

```json
{
  "session_id": "0190f3a4-c8b7-7e2d-9c1f-4b2a8d5e7f9c",
  "sequence": 42,
  /* cumulative_amount: 0.420 USDC authorized through voucher 42 */
  "cumulative_amount": "420000",
  "nonce": "bWFybWFsYWRlLW5vbmNlMTY",
  "signer_did": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d",
  "signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "verificationMethod": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d#key-1",
    "proofValue": "z3jXa9..."
  }
}
```

**Tempo settlement binding** (embedded in a TNIP-015 `MarketplaceReceipt.settlement`):

```json
{
  "chain": "eip155:<tempo_chain_id>",
  "tx_hash": "0xabc123def456...",
  "block_height": 18472998,
  /* amount: 0.420 USDC, smallest-unit integer string */
  "amount": "420000",
  "currency": "eip155:<tempo_chain_id>/erc20:<usdc_contract>",
  "settled_at": "2026-05-18T02:14:33Z",
  "conversion_attestation": {
    "source_asset": "tenzro:mainnet/native:tnzo",
    "target_asset": "eip155:<tempo_chain_id>/erc20:<usdc_contract>",
    "rate": "0.84",
    "rate_source_did": "did:tn:a3b7c12e-5d9f-4a8b-91c3-rate-source",
    "rate_observed_at_block": 18472900
  }
}
```

The signature over an `MppVoucher` is computed over the JCS canonical hash of the voucher record with `signature` removed. The wire format is vendor-neutral; mapping the voucher signature into EIP-712 typed data for on-chain settlement-contract verification is an implementation note (§7), not a wire requirement.

## 6. Security considerations

**Voucher replay.** An adversary replays a captured voucher to double-bill the payer or replay-credit the payee. Mitigation: `sequence` and `cumulative_amount` are strictly monotonic per session; a verifier that observes a non-monotonic voucher MUST refuse. Single-use enforcement over `(session_id, sequence, nonce)` is required at the payee.

**Session re-use.** An adversary opens a second session under the same `session_id` after the first session's `not_after` to confuse downstream settlement. Mitigation: §4.3 forbids `session_id` re-use. Verifiers MUST reject a session whose `session_id` has previously closed.

**Chain confusion.** An adversary forges a receipt whose `chain` claims a CAIP-2 chain different from the actual Tempo deployment the relying party expects. Mitigation: §4.1 requires verifiers to check `chain` against the configured `tempo_chain_id` and to check the CAIP-19 USDC contract against the configured deployment contract. A mismatch MUST be refused.

**HITL bypass.** A signer issues a voucher that exceeds the payer's TNIP-013 policy without obtaining a guardian approval. Mitigation: §4.5 requires `hitl_approval_ref` for vouchers above the policy cap; the on-chain validator module per TNIP-013 §4.2.1 is the primary control surface and re-checks at settlement-close time. Off-chain pre-validation in the signer is defense-in-depth; the validator module is authoritative.

**Double-close.** An adversary attempts to settle the same session twice with different voucher sets. Mitigation: `closed_at_block` is final; once set, the session is terminal. The MPP settlement contract on Tempo MUST reject a second close transaction for the same `session_id`.

**Currency-conversion manipulation.** An adversary names a rate source whose published rate diverges from the market rate at `rate_observed_at_block`. Mitigation: `rate_source_did` is auditable; relying parties bring their own trust list of acceptable rate sources. The protocol does not enforce a canonical rate source; a relying party that demands a specific rate-source DID set MUST document its requirements out-of-band.

**Session expiry without close.** A session reaches `not_after` without being closed on-chain. Mitigation: the payer MUST be able to recover escrowed funds via a refund transaction after `not_after`. Implementations SHOULD provide an off-chain monitor that automatically initiates refund after `not_after` elapses.

**TLS termination.** Wire records (`MppSession`, `MppVoucher`, settlement-binding fragments) transported over HTTP MUST be retrieved or delivered over TLS 1.3 or later.

## 7. Implementation notes

The Tempo deployment chain identifier (`tempo_chain_id`), the USDC TIP-20 contract address, the MPP session-router contract address, and any escrow / settlement contract addresses are deployment parameters declared per-implementation. Reference implementations and their deployment parameters are listed in the OAN registry. This spec does not enumerate them.

The wire signature over an `MppVoucher` is computed over the JCS canonical hash of the voucher record. Implementations that bridge to an on-chain MPP settlement contract on Tempo MAY map the same signed payload into an EIP-712 typed-data envelope for on-chain verification by the settlement contract; the EIP-712 typed-data mapping is an implementation detail of the on-chain settlement layer, not a wire requirement. Cross-vendor receipt verifiability lives at the JCS layer.

A minimum-viable Tempo-binding payer is approximately 700 lines: a JCS canonicalizer, a TNIP-012 hybrid signer, a TNIP-013 policy pre-validator and HITL escalation client, an `MppSession` builder, an `MppVoucher` issuer with strict monotonic-sequence enforcement, and a Tempo settlement-leg builder that conforms to §4.2.

A minimum-viable Tempo-binding payee is approximately 600 lines: a session validator, a voucher verifier with single-use ledger over `(session_id, sequence, nonce)`, a settlement-close caller, and a TNIP-015 receipt builder embedding the §4.2 settlement leg.

Conversion-rate sources are out of scope at the protocol layer. Implementations that price OAN records in TNZO and settle in stablecoins on Tempo SHOULD bind their chosen rate source as a TNIP-005 ValidationRecord attesting to the observed rate at `rate_observed_at_block`, and reference that ValidationRecord from the receipt's downstream audit trail.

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

- Tempo. *Tempo Network documentation.*
- TNIP-015 OAN Marketplace.
- TNIP-019 OAN Canton Binding.
- TNIP-020 OAN EVM Binding.
- TNIP-021 OAN Solana Binding.
- TNIP-022 OAN x402 Binding.
- Ethereum. *EIP-712: Typed structured data hashing and signing.*
- OWASP. *Agentic Security Top 10.* 2026.
- NIST. *FIPS 204: Module-Lattice-Based Digital Signature Standard (ML-DSA).* 2024.
