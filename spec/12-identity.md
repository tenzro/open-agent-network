# TNIP-012: OAN Identity

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

OAN Identity specifies the data model, registration semantics, lifecycle, and wire format for identities on the Open Agent Network. The model recognizes three normative classes — **human**, **delegated agent**, and **autonomous agent** — and defines a guardian-binding requirement for autonomous-class identities, a credential-backed KYC tier attestation system, and a cascading revocation rule that propagates across federated registries via TNIP-006. Identities resolve through TNIP-001 (Resolver) and bind to AgentCards. The canonical record lives on the OAN substrate; bindings to EVM (TNIP-020), Solana (TNIP-021), and Canton (TNIP-019) registries are OPTIONAL mirrors. The spec defines wire-level signature requirements (Ed25519 with ML-DSA-65 hybrid) but does not mandate a key-storage architecture; passkey-backed signers, MPC threshold custody, and HSM-backed keys are all conforming implementation choices.

## 3. Motivation

The agent web has two unsolved identity problems. First, "who is behind this agent?" — when an autonomous agent transacts, the counterparty needs a verifiable path to a responsible party without learning that party's personal data. Second, "how is authority bounded?" — an agent operating under delegation MUST NOT exceed the scope its principal granted, and a relying party MUST be able to detect when delegation has been revoked.

Existing standards address fragments. ERC-8004 registers agents on Ethereum but provides no human-binding primitive. Worldcoin and Civic verify humans but do not extend to agents. Centralized custody platforms (Coinbase, Fireblocks) solve trust by becoming the trusted intermediary. None provide an open, federated identity layer that distinguishes the three operational classes that the agent web actually needs.

OAN Identity provides that layer. The three classes are normatively distinguished. The guardian binding is enforced at registration and at revocation. KYC attestations are tier-tagged but PII-free. The wire format is JSON-Schema-validated and JCS-canonicalized. The canonical record lives on the OAN substrate; chain-specific mirrors are profiles, not the protocol.

## 4. Specification

### 4.1 The three identity classes

OAN Identity defines exactly three identity classes. The data model collapses delegated and autonomous agents into a single `Machine` variant differentiated by the presence or absence of a `controller_did`, but the spec MUST treat all three as normatively distinct.

| Class | Wire token | Distinguishing property | Required bindings |
|---|---|---|---|
| Human | `human` | A natural person. | KYC tier credential reference if `kyc_tier > 0`. |
| Delegated agent | `delegated_agent` | An agent operating under a named principal. | `controller_did` MUST be set to the principal's DID. |
| Autonomous agent | `autonomous_agent` | An agent with no human principal at the moment of action. | `guardian_attestation` MUST be present and valid (§4.3). |

A registry that returns an `IdentityRecord` whose `class` is not one of these three tokens is non-conformant. A relying party that observes such a record MUST refuse to transact.

The autonomous-vs-delegated distinction is normative and MUST NOT be blurred in protocol text, error messages, or operator tooling. An autonomous agent is not a delegated agent without a controller; the two classes carry different obligations on the guardian binding (§4.3) and different obligations on the relying party (TNIP-005 §4.8a).

### 4.2 The IdentityRecord

An `IdentityRecord` is a JSON document with the following top-level fields. The full JSON Schema is at `spec/wire/identity-record.schema.json`.

| Field | Type | Required | Description |
|---|---|---|---|
| `did` | string | MUST | The DID this record identifies. SHOULD use the protocol's preferred method `did:tn:` per TNIP-001. |
| `class` | string | MUST | One of `human`, `delegated_agent`, `autonomous_agent`. |
| `controller_did` | string (DID) | MUST-if `class=delegated_agent` | The principal's DID. The principal MUST be a `human` or `delegated_agent` class identity. |
| `guardian_attestation` | object | MUST-if `class=autonomous_agent` | Signed attestation binding the autonomous agent to a guardian (§4.3). |
| `kyc_tier` | integer | MUST | One of `0`, `1`, `2`, `3` (§4.4). Default `0`. |
| `kyc_tier_credential_ref` | string (URI) | MUST-if `kyc_tier > 0` | Reference to a TNIP-010 verifiable credential issued by a recognized verifier that attests the claimed tier. |
| `lifecycle_state` | string | MUST | One of `active`, `frozen`, `revoked`, `archived` (§4.6). |
| `verification_methods` | array | MUST | Public keys per W3C DID Core. Hybrid signing key pairs (§4.5) are expressed as paired entries. |
| `authentication` | array | MUST | References to the verification methods used for signing this record and for signing AgentCards under this DID. |
| `agent_card_ref` | string (URI) | MAY | URI of the AgentCard (TNIP-001) bound to this identity. |
| `spending_policy_ref` | string (URI) | MAY | Reference to a TNIP-013 spending policy advertisement. See §4.8. |
| `issued_at` | string (ISO 8601 UTC) | MUST | When this record was signed. |
| `expires_at` | string (ISO 8601 UTC) | MUST | When this record MUST be re-resolved. |
| `signature` | object | MUST | Detached signature over the canonical serialization of this record. |

Canonical serialization for signing is JCS (RFC 8785) over the record with the `signature` field removed. Implementations MUST use JCS; ad-hoc canonicalization MUST NOT be used.

### 4.3 Guardian binding (autonomous-class)

An autonomous agent MUST be bound to a guardian at the time of registration. The binding is expressed as a `guardian_attestation` object on the autonomous agent's `IdentityRecord`:

| Sub-field | Required | Description |
|---|---|---|
| `guardian_did` | MUST | DID of the guardian. The guardian MUST be a `human` class identity at the time of attestation. |
| `attested_at` | MUST | ISO 8601 UTC timestamp. |
| `scope` | MUST | Free-form string describing the scope of guardianship (e.g., `"financial-actions"`, `"all-actions"`). Advisory; binding semantics are defined by TNIP-013 spending policies. |
| `signature` | MUST | Detached signature by the guardian over the JCS canonicalization of the autonomous agent's `IdentityRecord` with the `guardian_attestation.signature` field removed. |

A registry that receives an autonomous-class registration MUST verify the guardian's signature against the guardian's `IdentityRecord` verification methods at the time of attestation. Registration MUST fail if the guardian DID does not resolve, if the guardian is not `class=human`, if the guardian's `lifecycle_state` is not `active`, or if the signature does not verify.

A relying party encountering an `autonomous_agent` record without a `guardian_attestation`, or with a `guardian_attestation` that fails verification, MUST refuse to transact and MUST surface a structured `missing_guardian_binding` error.

### 4.4 KYC tier attestations

KYC tiers are attestations, not data stores. No PII is carried on the wire. The four tiers are normative:

| Tier | Token | Semantic |
|---|---|---|
| 0 | `unverified` | No verification claim asserted. |
| 1 | `basic` | Email or equivalent unique-contact verification. |
| 2 | `enhanced` | Government identity verification with liveness signal. |
| 3 | `full` | Tier 2 plus jurisdiction-of-residence verification, or institutional equivalent. |

A tier above `0` MUST be backed by a TNIP-010 verifiable credential referenced from `kyc_tier_credential_ref`. The credential MUST be issued by an entity the relying party recognizes (the trust-root question is out of scope for this spec; relying parties MAY use TNIP-006 federation membership as a starting trust list).

A relying party that requires a tier above `0` MUST resolve the credential reference and MUST verify the credential signature, the credential's tier claim, and the credential's revocation status per TNIP-010.

Delegated agents and autonomous agents MAY inherit their principal's or guardian's KYC tier for verification purposes. The inheritance is computed by the relying party at resolution time; it MUST NOT be cached on the agent's `IdentityRecord` as a static field. The spec defines no `inherited_tier` field; relying parties compute the effective tier from the chain `agent → controller_did | guardian_did → human → kyc_tier`.

### 4.5 Wire signature requirements

Implementations MUST support hybrid signatures combining a classical primitive (Ed25519 or secp256k1) with ML-DSA-65 for post-quantum resistance, per the OAN PQ migration profile. The hybrid signature wire format dispatches on a leading tag byte:

| Tag | Meaning |
|---|---|
| `0x00` | Classical Ed25519 only. Permitted during the transitional period. |
| `0x01` | Classical secp256k1 only. Permitted during the transitional period. |
| `0x02` | Hybrid (classical + ML-DSA-65). REQUIRED for all records issued after the PQ cutover date. |

A verifier MUST verify both legs of a hybrid signature. Failure of either leg invalidates the signature.

The spec defines wire-level signature requirements only. The key-storage architecture is out of scope. Conforming implementations MAY use:

- a passkey-backed signer with WebAuthn / FIDO caBLE flows;
- a threshold multi-party computation custody pattern (e.g., FROST 2-of-3);
- a hardware security module;
- a TEE-resident signer with attestation;
- any combination of the above.

A `PluggableSigner` interface is RECOMMENDED so that custody is a user-configurable choice rather than a protocol-imposed default.

### 4.6 Lifecycle

An identity progresses through four states:

| State | Token | Semantic | Transitions |
|---|---|---|---|
| Active | `active` | The identity may transact. | `→ frozen`, `→ revoked`. |
| Frozen | `frozen` | The identity is temporarily disabled. Pending operations MUST NOT settle; new operations MUST be refused. Reversible. | `→ active` (by guardian or controller), `→ revoked`. |
| Revoked | `revoked` | The identity is permanently disabled. Irreversible. | `→ archived`. |
| Archived | `archived` | Terminal state for record-keeping. The identity MUST NOT be reactivated under the same DID. | (none) |

State transitions MUST be signed by an authorized party. For `human` identities, the identity's own key authorizes transitions. For `delegated_agent` identities, the controller's key OR the agent's own key authorizes transitions. For `autonomous_agent` identities, the guardian's key OR the agent's own key authorizes transitions.

Freeze is reversible by the authorizing party. Revoke is permanent and MUST cascade per §4.7.

### 4.7 Cascading revocation

A revocation of a `human` identity MUST cascade to all `delegated_agent` identities whose `controller_did` resolves to it and to all `autonomous_agent` identities whose `guardian_attestation.guardian_did` resolves to it. Cascade delivery MUST occur within bounded time: RECOMMENDED 60 seconds from the time the revoking registry signs the revocation event.

Cascade propagation uses TNIP-006 federation revocation broadcast. The wire envelope is:

| Field | Type | Required | Description |
|---|---|---|---|
| `event_type` | string | MUST | `"identity_revocation"`. |
| `subject_did` | string | MUST | The revoked identity's DID. |
| `subject_class` | string | MUST | The revoked identity's class at revocation time. |
| `revoked_at` | string (ISO 8601 UTC) | MUST | When the revocation was signed by the issuing registry. |
| `evidence_uri` | string (URI) | MAY | Pointer to a tamper-evident log entry per TNIP-001 §4.9 documenting the revocation cause. |
| `issuing_registry_did` | string (DID) | MUST | DID of the registry that signed the revocation. |
| `signature` | object | MUST | Detached signature by the issuing registry over the JCS canonicalization of this envelope with `signature` removed. |

A receiver that observes an `identity_revocation` event for a guardian or controller DID MUST apply revocation to all dependent agents in its local cache within the cascade-bound time and MUST re-broadcast the cascade per TNIP-006 fan-out rules. A receiver that has previously resolved a now-cascaded agent MUST refuse subsequent operations against that agent.

A relying party MAY independently re-resolve any identity at any time to detect revocation; the cascade is the lower-bound propagation channel, not the only one.

### 4.8 Composition with TNIP-013 (Spending Policies)

This spec does not define a spending policy schema. Spending policies — per-transaction caps, daily-spend windows, allowed-chains lists, HITL escalation thresholds — are defined in TNIP-013 and enforced at the signer. An `IdentityRecord` MAY publish a `spending_policy_ref` URI pointing at a TNIP-013 policy advertisement.

Enforcement is the signer's obligation. Off-protocol spend-policy resolution is defense-in-depth; the primary control is the policy bound to the signing material (smart-account validator module, capability caveat, signer-side runtime). A relying party that holds a cart exceeding a published policy cap MUST trigger the policy's HITL escalation surface (per TNIP-001 §4.2a `hitl_escalation`) before settlement.

### 4.9 Composition with TNIP-001 (Resolver)

An `IdentityRecord` MAY point at an AgentCard via `agent_card_ref`. The AgentCard carries the operational surface (transports, payments, skills); the `IdentityRecord` carries the class, guardian binding, lifecycle state, and KYC tier. The two records are signed independently; a verifier MUST verify both.

A resolver consuming an AgentCard whose underlying DID corresponds to a `delegated_agent` or `autonomous_agent` identity MUST fetch the `IdentityRecord` to determine the principal binding before authorizing consequential operations.

### 4.10 Multi-chain bindings

The canonical `IdentityRecord` lives on the OAN substrate and propagates via federation. Bindings to other chains are OPTIONAL mirrors:

- **EVM mirror** (per TNIP-020): the identity MAY be mirrored as an ERC-8004 Identity Registry entry on any EVM-compatible chain. The on-chain entry SHOULD carry the canonical `did` and a hash of the canonical `IdentityRecord` for integrity binding.
- **Solana mirror** (per TNIP-021): the identity MAY be mirrored as a Token-2022 soulbound NFT (R8004) on Solana.
- **Canton mirror** (per TNIP-019): the identity MAY be mirrored as a DAML party allocation with a DAML contract carrying the canonical fields.

This spec does not enumerate specific EVM chains, fee currencies, or mint costs; those are properties of specific mirror profiles, not the protocol. A relying party MAY accept a chain mirror as evidence of an identity's existence but MUST treat the OAN-substrate `IdentityRecord` as authoritative when the two disagree.

Settlement for OAN-substrate identity operations is in TNZO per TNIP-017. Settlement for mirror operations is determined by the mirror's binding profile.

### 4.11 Vendor neutrality (normative)

The protocol MUST NOT restrict identity issuance to specific organizations. Any party operating a conforming registry may issue identities for DIDs it controls. The protocol does not operate a canonical identity registry; multiple parallel registries coexist by design and federate via TNIP-006.

An implementation that registers only `human` identities (no agent classes) is non-conformant. An implementation that registers only on a single chain mirror without an OAN-substrate canonical record is non-conformant. An implementation that omits the guardian binding for autonomous agents is non-conformant.

## 5. Wire format

The `IdentityRecord` JSON Schema is at `spec/wire/identity-record.schema.json`. The schema is normative; this section is illustrative.

```json
{
  "did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "class": "autonomous_agent",
  "guardian_attestation": {
    "guardian_did": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d",
    "attested_at": "2026-05-01T00:00:00Z",
    "scope": "financial-actions",
    "signature": {
      "type": "HybridEd25519MlDsa65Signature2026",
      "verificationMethod": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d#key-1",
      "proofValue": "z4kBQ4..."
    }
  },
  "kyc_tier": 0,
  "lifecycle_state": "active",
  "verification_methods": [
    {
      "id": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1",
      "type": "HybridEd25519MlDsa65VerificationKey2026",
      "controller": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
      "publicKeyMultibase": "z6Mk..."
    }
  ],
  "authentication": ["did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1"],
  "agent_card_ref": "https://registry.example/.well-known/tn/agent-card/c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "spending_policy_ref": "https://registry.example/.well-known/tn/spending-policy/c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "issued_at": "2026-05-01T00:00:00Z",
  "expires_at": "2026-08-01T00:00:00Z",
  "signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "created": "2026-05-01T00:00:00Z",
    "verificationMethod": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1",
    "proofValue": "z3kBQ4..."
  }
}
```

A delegated-agent example replaces `class` with `delegated_agent`, removes `guardian_attestation`, and sets `controller_did` to the principal's DID. A human example sets `class` to `human` and omits both `controller_did` and `guardian_attestation`.

The TNIP-006 revocation envelope schema is at `spec/wire/identity-revocation-event.schema.json`.

## 6. Security considerations

**Forged guardian attestation.** An adversary issues an autonomous-agent registration with a forged guardian signature. Mitigation: registries MUST verify the guardian signature against the guardian's verification methods at registration time and MUST re-verify at revocation cascade time. The guardian's signing key compromise reduces to the standard key-compromise problem and is handled by the guardian rotating verification methods (which invalidates outstanding attestations and triggers re-attestation).

**Sybil guardian creation.** An adversary registers many `human` identities to act as guardians for many autonomous agents. Mitigation: relying parties that care about Sybil resistance MUST require `kyc_tier >= 1` (or higher) for guardians of autonomous agents transacting above a relying-party-defined threshold. The protocol does not enforce a Sybil-resistance floor; it provides the attestation primitive that relying parties use to enforce one.

**Class downgrade attack.** An adversary registers an autonomous agent as `delegated_agent` with a controller DID that resolves but is not legitimately the principal. Mitigation: a registry MUST verify that the `controller_did` is signed by the controller for any registration where the controller is asserted. Specifically, the registration request MUST include a controller-signed delegation authorizing the new identity, and the registry MUST verify the delegation before accepting the registration.

**Revocation propagation failure.** A federation member fails to relay a cascade event. Mitigation: the cascade-bound time is a floor, not a ceiling — relying parties MAY (and SHOULD, for consequential operations) independently re-resolve identities at action time rather than relying on cache freshness. TNIP-006 specifies the federation reliability properties.

**Key compromise and recovery.** A guardian's key is compromised. The compromised key may sign attestations creating new autonomous agents, or freeze/revoke legitimate agents. Mitigation: the protocol does not mandate a recovery mechanism (this is a custody concern, not a wire concern), but implementations SHOULD support multi-key authorization on identity-altering operations (e.g., a guardian's recovery process requires N-of-M social attestations or a hardware-rooted recovery key). The protocol's PluggableSigner stance (§4.5) makes recovery architecture a per-implementation choice.

**KYC credential forgery.** An adversary publishes an `IdentityRecord` with `kyc_tier: 3` and a forged credential reference. Mitigation: relying parties MUST resolve the credential and verify the issuer per TNIP-010. The protocol does not establish trust in specific issuers; relying parties bring their own trust list.

**TLS termination.** `IdentityRecord` and revocation events transported over HTTP MUST be retrieved over TLS 1.3 or later.

**Identity-class enforcement contributes to OWASP Agentic Top 10 mitigations** for excessive agency (via guardian-bound spending policies in TNIP-013), identity spoofing (via signed `IdentityRecord` and cascading revocation), and cross-agent escalation (via per-class scope isolation: each agent has its own DID, its own signing material, its own spending policy, and an explicit principal binding).

## 7. Implementation notes

A minimum-viable identity registry is ~1,200 lines: an `IdentityRecord` validator (JSON Schema), a JCS canonicalizer, a hybrid Ed25519/ML-DSA-65 signature verifier, a TNIP-001 cache for `verification_methods`, a TNIP-006 cascade producer/consumer, and a TNIP-010 credential verifier for KYC tier resolution.

The class enum collapses to a Rust-style sum type:

```
Identity = Human { kyc_tier, ... }
         | Machine { controller_did: Option<DID>, kyc_tier, ... }
```

`controller_did = None` indicates an autonomous agent (which MUST also carry a `guardian_attestation`). `controller_did = Some(did)` indicates a delegated agent (no `guardian_attestation` required; the controller is the responsible party). Implementations MAY collapse the data model this way as long as the three normative classes are preserved at the wire layer.

The cascading revocation behavior interacts with caching at every layer. Implementations SHOULD cap cache TTLs on identity resolutions at the cascade-bound time (60 seconds RECOMMENDED) and SHOULD re-resolve on consequential operations regardless of cache state.

For chain mirrors, an implementation MAY publish identity changes to the mirror asynchronously after the OAN-substrate write commits. The mirror's eventual consistency is acceptable because the OAN-substrate record is authoritative; mirror lag MAY cause relying parties on the mirror chain to see stale state, but does not cause the canonical state to be wrong.

Implementations are encouraged to expose an `IdentityRecord` retrieval interface alongside their TNIP-001 AgentCard retrieval interface at `/.well-known/tn/identity-record/<did-suffix>`.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- W3C. *Decentralized Identifiers (DIDs) v1.0.* W3C Recommendation, 2022.
- TNIP-001 OAN Resolver.
- TNIP-006 OAN Federation.
- TNIP-010 OAN Credentials Profile.
- TNIP-013 OAN Spending Policies.
- TNIP-017 OAN Settlement (TNZO binding).

### 8.2 Informative

- Ethereum. *ERC-8004: Trustless Agents.* Mainnet 2026-01-29.
- TNIP-019 OAN Canton Profile.
- TNIP-020 OAN EVM Profile.
- TNIP-021 OAN Solana Profile.
- Linux Foundation. *Agent-to-Agent Protocol.*
- Anthropic. *Model Context Protocol Specification.*
- OWASP. *Agentic Security Top 10.* 2026.
- NIST. *FIPS 204: Module-Lattice-Based Digital Signature Standard (ML-DSA).* 2024.
- W3C. *Verifiable Credentials Data Model 2.0.*
