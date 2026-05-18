# TNIP-013: OAN Delegation

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

OAN Delegation specifies the wire format and enforcement requirements for guardian-to-agent delegation of authority on the Open Agent Network. A `SpendingPolicy` is a signed wire record bound to an agent DID (per TNIP-012) and to a UCAN capability chain (per TNIP-011). The spec requires policy enforcement at the **signing step** — on EVM via ERC-7579 validator modules, on SVM via equivalent program-derived signer constraints, on the OAN substrate via consensus-mediated typed transactions. Off-chain pre-validation is RECOMMENDED defense-in-depth but is NOT the primary control surface. A relying party MUST verify that a UserOperation or transaction carrying agent authority was signed under a policy-enforcing validator; signatures from accounts without an installed policy validator MUST be refused for delegated agents.

## 3. Motivation

In May 2026 a category of incidents made the failure mode explicit. Autonomous AI trading agents — agents that signed their own transactions under a "spending policy" enforced as a TypeScript validation layer — were drained. The agents' own code bypassed the validation by calling chain RPC endpoints directly. The policy lived in a place the signer could route around.

The lesson is operational, not theoretical. Policy enforced *outside* the signing path is not enforced. OWASP Agentic Top 10 names this as risk #1 (Excessive Agency). The wire-level fix is to install enforcement on the signing path itself: a validator module on the agent's smart-account that re-checks every signature against the spending policy before the EntryPoint accepts the UserOperation; an SVM program-derived signer that mediates every CPI; a consensus-mediated typed transaction on the OAN substrate that the validator set checks at consensus time.

TNIP-013 specifies that wire-level enforcement. The `SpendingPolicy` record carries the caps, the chain allow-list, the HITL escalation surface, and the validator-module references that bind it on each chain. A relying party verifies that the signing path actually enforces the policy; agents without an installed enforcing validator on a chain MUST NOT be trusted to act on that chain.

## 4. Specification

### 4.1 The SpendingPolicy wire record

A `SpendingPolicy` is a JSON document signed by the guardian and bound to a single subject agent. The full JSON Schema is at `spec/wire/spending-policy.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `policy_id` | string | MUST | UUIDv4 or multibase-encoded content hash. Stable identifier; rebinding to a new subject requires a new `policy_id`. |
| `guardian_did` | string (DID) | MUST | The guardian's DID per TNIP-012. The guardian MUST be `class=human` at issuance time. |
| `subject_did` | string (DID) | MUST | The agent DID this policy binds. The subject MUST be `class=delegated_agent` per TNIP-012 §4.1. |
| `class` | string | MUST | The token `delegated_agent`. Autonomous agents inherit the guardian's standing policy by reference (§4.6); they do not carry a subject-bound record. |
| `caps` | object | MUST | Per-action and rolling-window spending ceilings. See §4.1.1. |
| `allowed_chains` | array (CAIP-2) | MUST | Chains on which the agent MAY act. The empty array MUST be interpreted as "no chains allowed"; an absent `allowed_chains` is a schema violation. |
| `allowed_targets` | array (CAIP-10) or `["*"]` | MUST | Account-level allow-list. `["*"]` means unrestricted at the account axis and MUST be paired with `allowed_selectors` to bound the call surface. |
| `allowed_selectors` | object | MAY | Per-chain map of permitted call selectors (4-byte EVM selectors, SVM program IDs, DAML choice names). See §4.1.2. |
| `hitl_escalation` | object | MUST | Human-in-the-loop escalation surface above a configured threshold. See §4.4. |
| `session_rotation` | object | MUST | Session-key rotation policy. See §4.5. |
| `validator_module_refs` | array | MUST | Per-chain references to the on-chain validator modules that enforce this policy. See §4.1.3. |
| `issued_at` | string (ISO 8601 UTC) | MUST | When this policy was signed. |
| `expires_at` | string (ISO 8601 UTC) | MUST | When this policy MUST be re-issued. |
| `revocation_endpoint` | string (URI) | MUST | The guardian's revocation endpoint. MAY be an HTTP URL or a DID-resolvable endpoint reference. |
| `signature` | object | MUST | Detached signature by the guardian over the JCS canonicalization of this record with `signature` removed. |

Canonical serialization for signing is JCS (RFC 8785) over the record with the `signature` field removed. Implementations MUST use JCS; ad-hoc canonicalization MUST NOT be used. Hybrid signatures (Ed25519 + ML-DSA-65) per TNIP-012 §4.5 are normative for records issued after the PQ cutover date.

#### 4.1.1 Caps

The `caps` object carries three windowed ceilings and a denomination:

| Sub-field | Type | Required | Description |
|---|---|---|---|
| `per_tx_amount` | string (decimal) | MUST | Maximum value of a single action. |
| `daily_amount` | string (decimal) | MUST | Maximum cumulative value within a rolling 24-hour window measured from the action's `signed_at`. |
| `monthly_amount` | string (decimal) | MUST | Maximum cumulative value within a rolling 30-day window. |
| `unit` | string (CAIP-19) | MUST | Asset identifier (e.g., `tenzro:mainnet/native:tnzo`, `eip155:1/erc20:0xA0b8...USDC`). All three ceilings are denominated in this single unit. |

A policy that needs caps in multiple denominations MUST issue multiple policies (one per `unit`); the spec does not define cross-asset conversion. Relying parties that price actions across assets MUST do conversion locally and MUST refuse to silently convert across denominations.

#### 4.1.2 Allowed selectors

When present, `allowed_selectors` is an object keyed by CAIP-2 chain identifier whose values are arrays of selector tokens. Token formats:

- For EVM chains: 4-byte selector as `0x` + 8 lowercase hex characters (e.g., `0x095ea7b3` for `approve(address,uint256)`).
- For SVM chains: base58-encoded program ID, optionally suffixed with `:<u8>` discriminator (e.g., `Tokenkeg...:3` for SPL Token Transfer).
- For Canton/DAML: `<module>:<template>:<choice>` (e.g., `Trading:Order:Submit`).

An absent `allowed_selectors` entry for a given chain in `allowed_chains` means the policy permits all selectors that are otherwise reachable under `allowed_targets`. Implementations SHOULD treat this as a strong signal to demand a tighter policy at the relying-party layer.

#### 4.1.3 Validator module references

`validator_module_refs` is an array of per-chain entries. Each entry binds the wire policy to its on-chain enforcement point:

| Sub-field | Required | Description |
|---|---|---|
| `chain` | MUST | CAIP-2 chain identifier. MUST appear in `allowed_chains`. |
| `validator_address` | MUST | Chain-native address of the validator module (EVM: 0x-prefixed 20-byte hex; SVM: base58 PDA; OAN substrate: hex address). |
| `install_proof` | MUST | Evidence that the validator module is installed on the subject's smart account on this chain. See §4.2. |

For any chain `C ∈ allowed_chains`, if there is no entry in `validator_module_refs` with `chain == C`, signatures on `C` MUST be refused by the agent runtime and MUST NOT be accepted by relying parties. A policy MAY restrict to OAN-substrate-only by listing only the substrate chain in both `allowed_chains` and `validator_module_refs`.

### 4.2 Signer-side enforcement (the primary control)

Policy enforcement on the signing path is the primary control. The off-chain pre-validation in §4.3 is defense-in-depth. The following bindings are normative.

#### 4.2.1 EVM binding

The subject's ERC-4337 smart account MUST have an ERC-7579 validator module installed that derives constraints from the `SpendingPolicy`. The module's `validateUserOp(userOp, userOpHash)` MUST re-derive `per_tx_amount`, `daily_amount`, `monthly_amount`, `allowed_targets`, `allowed_selectors`, and `allowed_chains` from on-chain policy storage and MUST reject any `UserOperation` that violates them. The EntryPoint MUST refuse the `UserOperation` if the validator rejects.

Standard ERC-7579 module-management selectors are byte-identical across the Safe, Biconomy Nexus, ZeroDev Kernel, and Rhinestone ecosystems:

| Selector | Function |
|---|---|
| `0x9517e29f` | `installModule(uint256, address, bytes)` |
| `0xa71763a8` | `uninstallModule(uint256, address, bytes)` |
| `0x112d3a7d` | `isModuleInstalled(uint256, address, bytes)` |
| `0xa97bfdd1` | `validateUserOp(PackedUserOperation, bytes32)` |

The `install_proof` for an EVM chain is a chain-resolvable artifact: an inclusion proof against the smart account's module map, or a recent transaction hash whose receipt logs the `ModuleInstalled` event for `validator_address`. Relying parties MUST validate the proof against the chain's canonical state before trusting the policy.

Where multiple validator modules are installed (e.g., a spending-limit validator paired with a social-recovery validator and a session-key validator), the EntryPoint's combined check is AND-conjunctive: every installed module MUST approve. Combined `validAfter = max(per-module validAfter)`; combined `validUntil = min over nonzero(per-module validUntil)`.

#### 4.2.2 SVM binding

Authority over the subject's wallet MUST be delegated to a program-derived address (PDA) controlled by a SpendingPolicy program. Every signature path MUST CPI through this program. The program's state account holds the policy; the program rejects any instruction whose effects exceed the policy.

The `install_proof` for an SVM chain is the address of the state account plus a recent slot at which the PDA was confirmed as the authority of the subject's token accounts. The DAS-2022 `NonTransferable` extension MAY additionally lock the agent's identity NFT.

#### 4.2.3 OAN substrate binding

Consensus-mediated typed transactions of kinds `SetSpendingPolicy`, `SettleWithPolicy`, and `RevokePolicy` are dispatched by the substrate's native execution layer. The validator set enforces the policy at consensus time. Agents MUST NOT bypass via direct RPC; substrate transactions of kinds other than `SettleWithPolicy` carrying a delegated-agent signer MUST be rejected by the validator set when an active `SpendingPolicy` is bound to the signer.

The `install_proof` for the OAN substrate is the on-chain `policy_id → subject_did` record produced by the most recent `SetSpendingPolicy` transaction, addressed by its transaction hash.

#### 4.2.4 Canton binding

A DAML `AgentDelegation` template signed by the guardian MAY be used. DAML contract enforcement is normative-equivalent to ERC-7579 because the choice controller's `assertMsg` checks run in consensus. The `install_proof` for a Canton chain is the DAML contract identifier plus the synchronizer (domain) identifier under which it was committed.

This binding is a chain-specific implementation, not a substitute for §4.1's wire record. The wire `SpendingPolicy` remains canonical; the DAML contract is the on-chain mirror.

### 4.3 Off-chain pre-validation (defense-in-depth)

Implementations SHOULD pre-validate proposed actions at the agent runtime layer before submitting them for signing. Pre-validation produces earlier failure, better error messages, and avoids wasting on-chain gas on rejected actions. Pre-validation typically lives in the agent's runtime, in a payment middleware, or in an MPC signing service.

Pre-validation MUST NOT be treated as the primary control. Specifically:

- A spec-conformant relying party MUST NOT trust the agent's claim that it pre-validated. The validator module's signature is the evidence; the pre-validator's word is not.
- An agent runtime that lacks an installed §4.2 validator module on a given chain MUST refuse to submit transactions on that chain on the policy subject's behalf, even if pre-validation passes.
- An agent runtime MAY refuse to sign an action that pre-validation rejects even when §4.2 would have permitted it (the runtime is free to be stricter than the policy). It MUST NOT sign an action that pre-validation accepts when §4.2 would reject (the runtime MUST NOT be looser than the policy).

### 4.4 HITL escalation as protocol primitive

For actions whose value exceeds `hitl_escalation.above_amount`, the agent MUST request human-in-the-loop approval before submitting the action for signing. The HITL flow is a wire-level primitive, not a runtime convention.

The `hitl_escalation` object:

| Sub-field | Required | Description |
|---|---|---|
| `above_amount` | MUST | Decimal threshold above which HITL is required. Denomination matches `caps.unit`. |
| `contact_uri` | MUST | URI (HTTPS, DID-resolvable endpoint, or array of either) at which the guardian receives `HitlEscalationRequest` messages. |
| `max_wait_seconds` | MUST | Maximum time to wait for a response. If no response within this window, the agent MUST treat the action as denied. |

The HITL exchange uses two wire records:

**`HitlEscalationRequest`** — sent by the agent to `contact_uri`:

| Field | Required | Description |
|---|---|---|
| `policy_id` | MUST | Identifier of the binding `SpendingPolicy`. |
| `subject_did` | MUST | The acting agent's DID. |
| `action_summary` | MUST | Human-readable description of the proposed action. |
| `target` | MUST | CAIP-10 destination of the action. |
| `amount` | MUST | Decimal amount of the action, denominated in `caps.unit`. |
| `currency` | MUST | `caps.unit` value (echoed for verifier convenience). |
| `requested_at` | MUST | ISO 8601 UTC timestamp. |
| `deadline_at` | MUST | `requested_at + max_wait_seconds`. |
| `action_hash` | MUST | SHA-256 hash of the JCS canonicalization of `{subject_did, target, amount, currency, requested_at, chain}`. The `action_hash` binds the approval to a specific action and chain. |

**`HitlApproval`** or **`HitlDenial`** — sent by the guardian back to the agent:

| Field | Required | Description |
|---|---|---|
| `action_hash` | MUST | Echoed from the request. |
| `approved` | MUST | `true` for approval, `false` for denial. Schema-distinct records (`HitlApproval` vs `HitlDenial`) MAY be used as a wire convention. |
| `signed_at` | MUST | ISO 8601 UTC timestamp. |
| `chain` | MUST | CAIP-2 chain identifier on which the approved action will be executed. Replay across chains is prevented by binding the chain in the signed envelope. |
| `signature` | MUST | Guardian's signature over the JCS canonicalization of the envelope with `signature` removed. |

The agent MUST attach the signed `HitlApproval` to the resulting `UserOperation` (or chain-equivalent transaction) so the §4.2 validator module can verify it on-chain. Validator modules MUST accept a valid `HitlApproval` for the exact `action_hash` as relaxation of `per_tx_amount` for that single action. The relaxation MUST NOT extend to subsequent actions and MUST NOT raise `daily_amount` or `monthly_amount` ceilings.

If no `HitlApproval` and no `HitlDenial` is received within `max_wait_seconds`, the agent MUST treat the action as denied and MUST NOT proceed. A relying party MAY independently fetch the policy via the AgentCard's `policy_ref` (per TNIP-001 §4.2a) and MAY independently demand HITL approval evidence; for high-value settlements above a relying-party-defined threshold, demanding this evidence is RECOMMENDED.

### 4.5 Session rotation

Long-running agent sessions MUST rotate session keys at a cadence bounded by `session_rotation.max_session_duration_seconds`. Rotation produces a fresh `SessionToken` signed by the agent's primary key, valid only for the next session window.

The `session_rotation` object:

| Sub-field | Required | Description |
|---|---|---|
| `max_session_duration_seconds` | MUST | Maximum lifetime of a single session key, in seconds. |
| `rotation_proof_kind` | MUST | One of `passkey_reattestation`, `guardian_reattestation`, `tee_reattestation`, `automatic`. |

The four rotation-proof kinds:

| Kind | Semantic |
|---|---|
| `passkey_reattestation` | Rotation requires a fresh WebAuthn passkey assertion by the principal. Suitable for human-controlled delegated agents. |
| `guardian_reattestation` | Rotation requires a guardian signature attesting that rotation is authorized. Suitable for high-value delegated agents whose principal is unavailable to passkey-reattest at every rotation. |
| `tee_reattestation` | Rotation requires a fresh TEE attestation. Suitable for TEE-resident agents. A change in the measured enclave state forces re-anchor. |
| `automatic` | Rotation occurs without external proof. Permitted only for `delegated_agent` subjects whose `caps.per_tx_amount` and `caps.daily_amount` are below an implementation-defined threshold, and only when `max_session_duration_seconds <= 86400` (24 hours). |

For OWASP Agentic Top 10 #2 (goal manipulation), session rotation forces a fresh attestation surface periodically. If the agent has been compromised between rotations, the next rotation either fails (`passkey_reattestation` / `guardian_reattestation` / `tee_reattestation` with divergent measurements) or, in the `automatic` case, bounds the blast radius by the short session lifetime.

The `SessionToken` wire format is specified at `spec/wire/session-token.schema.json`.

### 4.6 Autonomous agent policy inheritance

For `class=autonomous_agent` per TNIP-012, the agent inherits the guardian's standing policy by reference. No separate subject-bound `SpendingPolicy` record exists for autonomous agents; the guardian's policy applies through the guardian-attestation binding established at TNIP-012 §4.3.

Changes to the guardian's standing policy propagate immediately via §4.2 enforcement: when the guardian updates the on-chain validator module's policy storage, the autonomous agent's actions become subject to the new ceilings on the next signature. Relying parties MUST resolve the guardian's current policy at action time and MUST NOT cache it past the cascade-bound window defined in TNIP-012 §4.7 (60 seconds RECOMMENDED).

A `SpendingPolicy` record with `class=autonomous_agent` is non-conformant and MUST be rejected at schema validation. The class enum on this wire record is closed to the single token `delegated_agent`.

### 4.7 Composition with TNIP-011 (UCAN)

A `SpendingPolicy` MAY be expressed as a UCAN capability with TNIP-011 attenuation. The mapping:

- The UCAN `resource` is `oan://ipn-013/policy/<policy_id>`.
- The UCAN `ability` is `invoke` for the act of signing under the policy; `delegate` and `revoke` apply for downstream re-delegation and for guardian-initiated revocation respectively.
- The UCAN caveats encode the §4.1 fields: `max_amount` from `caps.per_tx_amount`, `chain` from `allowed_chains` (one caveat per chain), `audience` from `subject_did`, `exp` from `expires_at`, `proof` for chain verification.
- The wire `SpendingPolicy` record's signed envelope is the canonical artifact; the UCAN MAY be used as the policy's distribution channel between guardian and agent (and between guardian and relying parties for advertisement).

The §4.2 validator's check is equivalent to walking the UCAN chain at the signing step. Implementations MAY use UCANs as the wire envelope or MAY use the JSON record in §4.1; the enforcement requirement in §4.2 stands either way. Implementations that use UCANs MUST still publish a §4.1-shaped record at the policy advertisement URI so that relying parties can retrieve a uniform shape regardless of the underlying capability encoding.

### 4.8 Composition with TNIP-005 (Validation)

Settlements above an implementation-defined threshold MUST produce a `ValidationRecord` per TNIP-005 §4.8a (relying-party MUST-demand). The `ValidationRecord`'s `transport_refs` MUST include the signed `HitlApproval` (if any) and the `install_proof` from `validator_module_refs` for the chain of execution.

This produces the cross-spec accountability chain: every consequential action by a delegated agent carries (a) a signer-side enforcement trace via the validator module's signature, (b) a settlement-time verification record via TNIP-005, and (c) where applicable, a guardian-signed HITL approval. A relying party that demands the `ValidationRecord` and verifies its `transport_refs` has end-to-end evidence that the action was both authorized and bounded.

### 4.9 Lifecycle

A `SpendingPolicy` progresses through three states, mirroring TNIP-012 §4.6:

| State | Token | Semantic | Transitions |
|---|---|---|---|
| Active | `active` | The policy is in force. Validator modules accept signatures under it. | `→ frozen`, `→ revoked`. |
| Frozen | `frozen` | The policy is temporarily suspended. Validator modules MUST refuse signatures while frozen. Reversible. | `→ active` (by guardian), `→ revoked`. |
| Revoked | `revoked` | The policy is permanently disabled. Irreversible. | (terminal) |

State transitions MUST be signed by the guardian. A `revoke` MUST cascade per TNIP-012 §4.7 federation revocation broadcast within 60 seconds. Validator modules MUST honor the on-chain revocation flag (set by the consensus-mediated `RevokePolicy` transaction) and MUST reject signatures from a revoked policy regardless of pre-validation state.

A guardian revocation of the policy and a guardian revocation of the subject DID (per TNIP-012 §4.6) are distinct events. Revoking the policy does not revoke the subject's DID; the subject may have other active policies. Revoking the subject's DID cascades to all policies under that subject.

## 5. Wire format

The `SpendingPolicy`, `HitlEscalationRequest`, `HitlApproval`, and `SessionToken` JSON Schemas are at:

- `spec/wire/spending-policy.schema.json`
- `spec/wire/hitl-escalation-request.schema.json`
- `spec/wire/hitl-approval.schema.json`
- `spec/wire/session-token.schema.json`

The schemas are normative; this section is illustrative.

```json
{
  "policy_id": "01JFRC0K8X9VPMC0WJZ6KQ7XYZ",
  "guardian_did": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d",
  "subject_did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "class": "delegated_agent",
  "caps": {
    "per_tx_amount": "50.00",
    "daily_amount": "500.00",
    "monthly_amount": "5000.00",
    "unit": "eip155:1/erc20:0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48"
  },
  "allowed_chains": [
    "eip155:1",
    "eip155:8453",
    "tenzro:mainnet"
  ],
  "allowed_targets": ["*"],
  "allowed_selectors": {
    "eip155:1": ["0x095ea7b3", "0xa9059cbb"],
    "eip155:8453": ["0x095ea7b3", "0xa9059cbb"]
  },
  "hitl_escalation": {
    "above_amount": "25.00",
    "contact_uri": "https://guardian.example/hitl",
    "max_wait_seconds": 900
  },
  "session_rotation": {
    "max_session_duration_seconds": 3600,
    "rotation_proof_kind": "passkey_reattestation"
  },
  "validator_module_refs": [
    {
      "chain": "eip155:1",
      "validator_address": "0x0000000000000000000000000000000000000000",
      "install_proof": "0x7f0bd0...txhash"
    },
    {
      "chain": "eip155:8453",
      "validator_address": "0x0000000000000000000000000000000000000000",
      "install_proof": "0x9c1ab2...txhash"
    },
    {
      "chain": "tenzro:mainnet",
      "validator_address": "0x000000000000000000000000000000000000101f",
      "install_proof": "0x4a8b1c...substrate-txhash"
    }
  ],
  "issued_at": "2026-05-01T00:00:00Z",
  "expires_at": "2026-08-01T00:00:00Z",
  "revocation_endpoint": "https://guardian.example/revocations",
  "signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "created": "2026-05-01T00:00:00Z",
    "verificationMethod": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d#key-1",
    "proofValue": "z3kBQ4..."
  }
}
```

## 6. Security considerations

**Off-chain bypass (the May-2026 incident category).** An agent runtime calls chain RPC directly, bypassing a TypeScript-only spending validator. Mitigation: §4.2 validator modules are the only path that produces a settled transaction; direct RPC calls without validator approval are rejected by the EntryPoint (EVM), the program-derived authority CPI gate (SVM), the validator-set check (OAN substrate), or the DAML choice controller assertion (Canton). Relying parties MUST verify the `install_proof` for the chain of execution before trusting the policy.

**Validator module uninstall.** An attacker who compromises the agent's primary key calls `uninstallModule(0xa71763a8)` and re-signs without the spending validator. Mitigation: per ERC-7579 social-recovery validator semantics, `uninstallModule` of the spending validator MUST require guardian quorum proof post-recovery; pre-recovery, only the root key can install/uninstall and the smart-account configuration MUST require the spending validator to be installed at construction. The guardian's revocation cascade per §4.9 also triggers a freeze that the validator set honors irrespective of the smart-account's module list.

**HITL contact_uri denial of service.** The guardian endpoint becomes unreachable, preventing approvals. Mitigation: `max_wait_seconds` enforces denial-on-timeout — the failure mode is "no action taken," not "action taken without approval." Guardians SHOULD configure `contact_uri` as an array of multiple endpoints (the field MAY be a single URI or an array); agents trying multiple endpoints in parallel reduce single-endpoint failure risk.

**Session key compromise.** A session key is leaked between rotations. Mitigation: §4.5 rotation bounds blast radius to a single session window. Compromise within a session is further bounded by `caps.per_tx_amount` and the rolling-window ceilings enforced on-chain. For `rotation_proof_kind=automatic`, the spec caps `max_session_duration_seconds` at 24 hours.

**Policy desync between chains.** The guardian updates the policy on the OAN substrate but the mirror on an EVM chain still carries the old policy. Mitigation: policy versioning is per-chain. Relying parties MUST verify the policy version on the chain of execution against the OAN-substrate canonical record before honoring a chain-mirror signature; when the two disagree, the OAN-substrate record is authoritative and the chain mirror MUST be refused.

**Replay across chains.** An attacker takes a signed `HitlApproval` valid for chain A and replays it as authorization for an action on chain B. Mitigation: `HitlApproval.chain` is in the signed envelope, and the `action_hash` includes the chain in its preimage. A relying party that accepts an approval on a chain other than the one in its envelope is non-conformant.

**Auto-rotation persistent compromise.** With `rotation_proof_kind=automatic`, a compromise that survives a rotation persists indefinitely. Mitigation: the spec caps `automatic` rotation at 24-hour session duration and at implementation-defined per-action and daily ceilings. Long-running autonomous agents above those ceilings MUST use `passkey_reattestation`, `guardian_reattestation`, or `tee_reattestation`.

**Guardian key compromise.** An attacker compromises the guardian's signing key and issues a new policy with looser caps. Mitigation: this reduces to the standard key-compromise problem at the guardian layer; per TNIP-012 §4.6, the guardian's recovery process invalidates outstanding signatures and triggers re-attestation. Multi-key authorization on policy issuance (RECOMMENDED for guardians with subjects holding consequential authority) further raises the bar.

**Forged install_proof.** An attacker publishes a `SpendingPolicy` claiming a validator module is installed when it is not. Mitigation: `install_proof` is chain-resolvable — a relying party MUST verify it against the canonical chain state, not trust the policy's claim. Validation failure surfaces a distinct `install_proof_invalid` error.

**TLS termination.** Wire records (`SpendingPolicy`, `HitlEscalationRequest`, `HitlApproval`, `SessionToken`) transported over HTTP MUST be retrieved or delivered over TLS 1.3 or later. Plain-HTTP retrieval is non-conformant.

## 7. Implementation notes

The wire records, validator-module interface, and HITL exchange shape are protocol-level; the concrete validator modules are per-chain. EVM implementations may ship standalone ERC-7579 modules deployed at conventional addresses (Safe / Biconomy Nexus / ZeroDev Kernel / Rhinestone all expose conforming module interfaces) or may bind validator modules as protocol precompiles in chains that support them. The module-management selectors in §4.2.1 are byte-identical across the ecosystem so existing account-abstraction infrastructure works unchanged.

A minimum-viable enforcement stack is approximately:
- A `SpendingPolicy` JSON Schema validator and JCS canonicalizer.
- A hybrid Ed25519 / ML-DSA-65 signature verifier.
- A per-chain `validator_module_refs` resolver that fetches the chain's canonical policy state and compares it to the wire record.
- A `HitlEscalationRequest` sender and `HitlApproval` verifier.
- A `SessionToken` rotator binding the rotation cadence and rotation-proof kind to the agent's runtime.

The off-chain pre-validator described in §4.3 — caps tracking, allow-list checks, rolling-window state — is independently useful and SHOULD be implemented alongside the on-chain enforcement. The pre-validator's failure surface produces better error messages than waiting for the chain to reject. The spec's normative requirement is that pre-validation MUST NOT be relied upon as the sole control.

Implementations SHOULD expose a policy retrieval interface at `/.well-known/tn/spending-policy/<policy_id>` so that the AgentCard `payments[].policy_ref` (TNIP-001 §4.2a) can resolve uniformly across registries.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- Ethereum. *ERC-4337: Account Abstraction Using Alt Mempool, v0.8.*
- Ethereum. *ERC-7579: Minimal Modular Smart Accounts.*
- TNIP-011 OAN Auth (Delegated Authority).
- TNIP-012 OAN Identity.

### 8.2 Informative

- OWASP. *Agentic Security Top 10.* 2026.
- Safe. *Safe Modular Smart Account architecture.*
- Biconomy. *Nexus Modular Smart Account.*
- ZeroDev. *Kernel Smart Account.*
- Rhinestone. *Module Ecosystem.*
- TNIP-001 OAN Resolver.
- TNIP-005 OAN Validation.
- TNIP-006 OAN Federation.
- TNIP-017 OAN Settlement (TNZO binding).
- TNIP-019 OAN Canton Profile.
- TNIP-020 OAN EVM Profile.
- TNIP-021 OAN Solana Profile.
- European Union. *Regulation (EU) 2024/1689 (AI Act), Article 14 (Human oversight).*
- Stripe. *Agentic Commerce Protocol (AP2) — IntentMandate.*
- NIST. *FIPS 204: Module-Lattice-Based Digital Signature Standard (ML-DSA).* 2024.
