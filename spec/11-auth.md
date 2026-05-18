# TNIP-011: OAN Auth (Delegated Authority)

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Auth specifies how an OAN agent or user delegates capabilities to another agent in a verifiable, revocable, and offline-checkable way. The spec profiles UCAN 1.0 (User-Controlled Authorization Networks) and ZCAP-LD (Authorization Capabilities for Linked Data) for use across the OAN stack: an AgentCard (TNIP-001) MAY publish capability roots; a Skill manifest (TNIP-002) MAY require specific capabilities; a Memory ACL (TNIP-009) MAY accept UCANs as `delegate` capability bearers; a ProviderCard (TNIP-008) MAY accept UCAN-bearing requests for credential-bound model access. The profile constrains which UCAN/ZCAP features are normative, defines the OAN capability namespace, and specifies offline verification and revocation semantics. The spec does not invent capability cryptography; it picks specific drafts and mandates conforming use.

## 3. Motivation

Agentic systems delegate constantly. A user instructs an assistant agent; the assistant invokes a search agent; the search agent invokes a payment agent. Each delegation is a scoped, time-bounded grant of authority. Today these are bolted on with bearer tokens, OAuth scopes, or proprietary token schemes. None compose well across organization boundaries.

UCAN and ZCAP-LD are the right primitives. UCAN is widely deployed in IPFS-adjacent ecosystems (Fission, Storacha) and supports offline verification via DID-rooted chains. ZCAP-LD is the W3C-aligned counterpart with Data Integrity proofs, used in Solid and W3C VC contexts. Neither has been profiled for the agent web. OAN Auth picks the profile.

This spec also addresses the principle that agent authority MUST be auditable. Every action an agent takes on a user's behalf SHOULD be traceable to a specific capability the user granted, with a specific scope and expiration. UCAN/ZCAP chains provide the audit trail; OAN Auth specifies how.

## 4. Specification

### 4.1 Profile choice

A conforming implementation MUST support, at minimum, **UCAN 1.0** as defined in `ucan-wg/spec` [VERIFY current version]. Implementations MAY additionally support ZCAP-LD per the W3C CCG draft.

UCAN tokens use:
- Signing: Ed25519 (RECOMMENDED) or P-256.
- Encoding: JWT (RFC 7519) with the UCAN payload claims.
- Issuer/audience: DID (per TNIP-001 — `did:tf`, `did:web`, `did:key`, `did:plc`).
- Capabilities: `(resource, ability, caveats)` tuples, namespaced.

### 4.2 The OAN capability namespace

OAN reserves the URI scheme `oan://` for capability resources. The structure is:

```
oan://<spec-id>/<resource-type>/<resource-id>
```

Examples:

| URI | Meaning |
|---|---|
| `oan://ipn-001/agent-card/did:tn:c1f4...` | Authority over an AgentCard. |
| `oan://ipn-002/skill/did:tn:.../canton-trade-settler@1.2.3` | Authority over a Skill. |
| `oan://ipn-008/provider/did:tn:.../models/llama-3.1-70b-instruct` | Authority to invoke a specific model on a specific provider. |
| `oan://ipn-009/memory/<record_id>` | Authority over a MemoryRecord. |
| `oan://ipn-005/validation/<record_id>` | Authority to issue a ValidationRecord. |

The `ability` token follows REST-like verbs:

| Ability | Meaning |
|---|---|
| `read` | Read the resource. |
| `write` | Modify the resource. |
| `invoke` | Call an interface (e.g., invoke an inference endpoint). |
| `delegate` | Delegate this capability further. |
| `revoke` | Revoke a previously delegated capability. |

Implementations MAY define additional abilities under `x-` prefix; `ability=*` SHOULD NOT be used in production deployments (over-broad authorization is an antipattern).

### 4.3 Caveats

A capability MAY carry caveats that further restrict its use:

| Caveat | Type | Meaning |
|---|---|---|
| `nbf` / `exp` | Unix seconds | Not-before / expires-at. |
| `nnc` | string | Nonce for replay protection. |
| `max_uses` | integer | Maximum invocations. |
| `max_amount` | `{unit, amount}` | Maximum settlement amount per invocation (e.g., for payment scoping). |
| `chain` | CAIP-2 | Restrict to specific chain. |
| `region` | ISO-3166 | Restrict to specific region. |
| `audience` | DID | Restrict the audience that may exercise this capability. |
| `proof` | UCAN URI | Pointer to parent capability for chain verification. |

Caveats are conjunctive: all MUST hold for a capability to be valid.

### 4.4 The capability chain

A UCAN chain is a sequence of UCANs where each successor's `proof[]` references the predecessor. Chain validity rules:

1. The root capability is rooted at a self-issued capability of the resource owner (proof of ownership is via TNIP-001 DID resolution).
2. Each successor MUST be issued by the audience of the predecessor.
3. Each successor's capabilities MUST be a subset (attenuation) of the predecessor's capabilities — narrower abilities, narrower caveats. Broadening a capability invalidates the chain.
4. Each successor's `nbf`/`exp` MUST be within the predecessor's window.
5. All signatures in the chain MUST verify against the issuer's TNIP-001-resolvable verification methods.

A verifier MUST walk the entire chain. A break in any of the rules invalidates the entire chain.

### 4.5 Composition with TNIP-001 (Resolver)

An AgentCard MAY publish a `capability_roots[]` array (added as an extension to `spec/wire/agent-card.schema.json`):

```json
"capability_roots": [
  {
    "resource": "oan://ipn-009/memory/*",
    "delegated_to": "did:tn:assistant-...",
    "abilities": ["read"],
    "caveats": {"exp": 1735689600},
    "ucan": "..."
  }
]
```

This makes a user's standing delegations discoverable to anyone they interact with. Capability roots SHOULD be opt-in (privacy-sensitive); implementations MAY publish them only via redacted-card disclosure (TNIP-010 §4.3).

### 4.6 Composition with TNIP-005 (Validation)

A ValidationRecord MAY include a `capability_proof` field referencing the UCAN under which the work was performed. This binds the work to its authorization chain — a critical audit primitive for regulated deployments.

### 4.7 Composition with TNIP-008 (Compute)

A ProviderCard's `models[].credential_requirements[]` (per TNIP-010 §4.5) MAY be expressed equivalently as a UCAN capability requirement. An invoking agent presents a UCAN proving the requisite credential or grant; the provider verifies the chain offline.

This enables a clean composability: a user grants an assistant `oan://ipn-008/provider/<provider>/models/<model> invoke`, the assistant invokes, the provider verifies the UCAN chain back to the user's DID. No bearer-token middleware is required.

### 4.8 Composition with TNIP-009 (Memory)

An ACL entry on a MemoryRecord (TNIP-009 §4.2) MAY reference a UCAN URI rather than enumerating per-DID capabilities. The runtime fetches and verifies the UCAN at access time.

A delegation chain on memory enables, e.g., a user to grant their primary agent `read` on all `semantic` memories, and the primary agent to onward-delegate `read` to a single sub-agent for the duration of a single task.

### 4.9 Revocation

Revocation is supported via:

1. **Time-bounded expiration.** The simplest mechanism; preferred where possible.
2. **Status list.** A UCAN MAY carry a `status_list_uri` caveat. Verifiers fetch the list and refuse if the UCAN is revoked. This is analogous to Bitstring Status List 2021 from TNIP-010.
3. **On-chain revocation registry.** A UCAN MAY reference an on-chain registry (CAIP-2 chain id + contract address) where revocations are recorded. Verifiers query the chain.

A verifier MUST respect the most-restrictive revocation mechanism declared in the chain.

### 4.10 Offline verification

UCAN chains MUST be offline-verifiable when revocation status is not declared (i.e., expiration-only chains). This means:

- All issuer/audience public keys MUST be retrievable from cached TNIP-001 resolutions.
- All signatures MUST verify with cached materials.
- All caveats MUST be checkable against cached state plus current time.

When revocation status IS declared, online checks are required at most once per token lifetime (status lists are cacheable per HTTP cache headers).

### 4.11 Vendor neutrality (normative)

The profile picks UCAN 1.0 as the baseline; ZCAP-LD is permitted but not required. This is a deliberate narrowing for interoperability, parallel to TNIP-010's profile choices.

The protocol MUST NOT restrict capability issuance to specific organizations. Any DID may issue a capability for resources it controls.

The protocol does not operate a canonical capability registry, status list, or revocation chain. Multiple parallel deployments coexist by design.

## 5. Wire format

UCAN tokens are JWTs per RFC 7519. The payload schema is at `spec/wire/ucan-payload.schema.json`.

The capability-root extension to AgentCard is described in §4.5; schema is added to `spec/wire/agent-card.schema.json` as a future amendment.

## 6. Security considerations

**Confused deputy.** A high-authority issuer delegates broadly to a less-trusted agent which sub-delegates beyond its trust. Mitigation: §4.4 attenuation; clients SHOULD review delegation chains before granting.

**Token theft.** A leaked UCAN is replayed. Mitigation: short `exp`; `audience` caveat binding to recipient DID; `nnc` for one-shot use.

**Long-chain DoS.** A maliciously long chain consumes verifier resources. Mitigation: implementations SHOULD cap chain depth (RECOMMENDED: 8); chains exceeding the cap MUST be refused.

**Time skew.** Verifier and issuer clocks disagree. Mitigation: implementations SHOULD allow modest skew (RECOMMENDED: 60 seconds); large skew is a configuration error.

**Revocation race.** A token revoked between cache fetch and use. Mitigation: high-stakes operations SHOULD re-check revocation at use time even if cached.

**Caveat under-enforcement.** A verifier ignores `chain` or `region` caveats. Mitigation: all caveats are conjunctive and MUST hold; missing-caveat-handling SHOULD default to refusing the capability.

**Offline-only contexts.** A revocation-list-required chain in an offline context fails closed. This is the correct behavior; offline contexts SHOULD prefer expiration-only chains.

**Privacy of delegation graphs.** Public capability roots reveal who an agent has delegated to. Mitigation: §4.5 capability roots are OPT-IN; sensitive delegations remain private (held by the audience, not published).

## 7. Implementation notes

A minimum-viable UCAN implementation is ~600 lines:

- A JWT parser (any standard library).
- A UCAN-payload validator (capabilities, caveats).
- A chain walker (proof[] traversal with attenuation checks).
- A signature verifier (Ed25519, P-256).
- An TNIP-001 cache for issuer public keys.

Reference UCAN libraries exist in TypeScript (`@ucans/ucans`), Rust (`rs-ucan`), Go (`go-ucan`), and Python (`py-ucan`).

For OAN-specific capability namespacing, implementations SHOULD publish their capability schema (machine-readable list of supported `(resource-type, ability)` pairs) so verifiers can validate.

For payment-bound capabilities (e.g., `max_amount` caveats), a payment runtime that exercises the capability MUST decrement against the cap; chained delegations require careful accounting if the cap is shared.

The reference Tenzro implementation issues UCANs from `tenzro-identity::IdentityRegistry` accounts. Other implementations (Spruce, Fission, custom) are encouraged.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174.*
- IETF. *RFC 7519: JSON Web Token (JWT).*
- IETF. *RFC 8785: JSON Canonicalization Scheme.*
- UCAN Working Group. *UCAN 1.0 Specification* [VERIFY current revision].
- TNIP-001 OAN Resolver.

### 8.2 Informative

- W3C CCG. *Authorization Capabilities for Linked Data (ZCAP-LD).*
- Solid Project. *WebID-OIDC and capability profiles.*
- W3C. *Verifiable Credentials Data Model 2.0.*
- TNIP-010 OAN Credentials Profile.
- Fission. *UCAN Specification.*
- Storacha. *UCAN-based delegation.*
