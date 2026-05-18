# TNIP-001: OAN Resolver

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

OAN Resolver specifies the resolution interface from a Decentralized Identifier (DID) to an AgentCard — the operational record an agent needs to be reachable, executable, and payable. Resolvers MUST handle the protocol's preferred DID method (`did:tn:`) and MUST handle adapter resolution for at least `did:web`, `did:key`, and registered blockchain DID methods. AgentCards are JSON-Schema-validated documents published at `/.well-known/tn/agent-card.json` (HTTP-resolvable DIDs) or at the location defined by the DID method (other DIDs). Every AgentCard carries a signature bound to the DID's public key; unsigned cards MUST NOT resolve.

## 3. Motivation

The agent web needs globally addressable names. Three forces are in tension. First, DNS is the existing name system, but DNS names a domain, not an agent — a single domain can host hundreds of agents. Second, three competing IETF drafts (ANS by OWASP, DNS-AID by Infoblox, AgentDNS by China Telecom) propose extensions but have not converged. Third, the W3C DID Working Group has standardized the `did:*` data model and produced a long list of methods; resolution interfaces vary per method.

OAN Resolver does not pick a winner among the IETF drafts and does not deprecate DIDs. It specifies the layer above: given a DID — by any method — produce a signed AgentCard. The AgentCard is the operational record. An agent that cannot be resolved to an AgentCard cannot be reached.

## 4. Specification

### 4.1 The DID method `did:tn:`

The protocol's preferred DID method is `did:tn:`. The method-specific identifier is a UUIDv4 (lowercase hex, hyphens included) or a content-addressed hash (multibase-encoded SHA-256). Examples:

```
did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e
did:tn:zQmXoypizjW3WknFiJnKLwHCnL72vedxjQkDDP1mXWo6uco
```

A DID document for `did:tn:` is the AgentCard itself; the AgentCard schema is a strict superset of the W3C DID Document v1.0 data model.

### 4.2 The AgentCard

An AgentCard is a JSON document with the following top-level fields. `MUST` fields are required; `MAY` fields are optional. The full JSON Schema is at `spec/wire/agent-card.schema.json`.

| Field | Type | Required | Description |
|---|---|---|---|
| `did` | string | MUST | The DID this AgentCard resolves. |
| `version` | integer | MUST | Monotonically increasing version of this card. |
| `issued_at` | string (ISO 8601 UTC) | MUST | When this card was signed. |
| `expires_at` | string (ISO 8601 UTC) | MUST | When this card MUST be re-resolved. |
| `verification_methods` | array | MUST | Public keys per W3C DID Core. |
| `authentication` | array | MUST | Reference to verification methods used for signing. |
| `transports` | array | MUST | List of supported transports (MCP, A2A endpoints). |
| `payments` | array | MUST-if-payable | List of supported payment endpoints (AP2, x402, MPP, ACP, native TNZO settlement). An agent that accepts payment for any transport endpoint MUST publish at least one entry; see §4.2a. |
| `skills` | string (URI) | MAY | URI of the skill manifest set (per TNIP-002). |
| `mesh_pointers` | array | MAY | Mesh storage pointers (per TNIP-003). |
| `validation_refs` | array | MAY | References to ValidationRecord registries (per TNIP-005). |
| `handles` | array | MAY | Bound handles per TNIP-007. Each entry: `{handle, root, primary?}`. Advisory; authoritative resolution is per TNIP-007. |
| `also_known_as` | array | MAY | Other DIDs this AgentCard recognizes as identifying the same agent. Used for account migration per §4.7. |
| `migrated_from` | string (DID) | MAY | Predecessor DID. When present, MUST be co-signed by the predecessor key (see §4.7). |
| `migrated_to` | string (DID) | MAY | Successor DID. Set on a card that is being deprecated in favor of a new DID. |
| `audit_log` | object | MAY | Tamper-evident log endpoint per `gap-analysis-2026-05` M6. Fields: `endpoint`, `format`, `retention`. |
| `credentials` | array | MAY | Bound Verifiable Credentials per TNIP-010 §4.2. |
| `capability_roots` | array | MAY | Standing UCAN delegations per TNIP-011 §4.5. |
| `memory` | array | MAY | Memory entry-points per TNIP-009 §4.5. |
| `discover_hints` | object | MAY | Hints for indexers (per TNIP-004). |
| `signature` | object | MUST | Detached signature over the canonical serialization of this card. |

Canonical serialization for signing is JCS (RFC 8785, JSON Canonicalization Scheme) over the card with the `signature` field removed. Implementations MUST use JCS; ad-hoc canonicalization MUST NOT be used.

### 4.2a Payments at the wire

An AgentCard that advertises any payable surface MUST publish at least one entry in the `payments` array. A surface is "payable" when (a) any transport endpoint requires payment for any operation, (b) any skill in the linked manifest carries a non-zero price, (c) any TNIP-008 Compute provider card linked from this AgentCard advertises non-zero pricing, or (d) the publisher otherwise intends to accept value transfer in exchange for work.

Each `payments[]` entry MUST carry:

| Sub-field | Required | Description |
|---|---|---|
| `protocol` | MUST | One of `tnzo-native`, `ap2`, `x402`, `mpp`, `acp`, or a registered alternative published in the OAN protocol registry. |
| `url` | MUST | HTTPS endpoint that accepts the named protocol's challenge / payment flow. |
| `accepted_settlement` | MUST | Array of CAIP-19 asset identifiers the endpoint accepts (e.g., `eip155:1/erc20:0xA0b8...USDC`, `tenzro:mainnet/native:tnzo`, `eip155:tempo/erc20:...usdc`). |
| `policy_ref` | MUST-if-delegated | URI of the spending-policy advertisement (per TNIP-013). An agent operating under guardian delegation MUST publish a `policy_ref` so verifiers can independently fetch the cap and HITL-escalation rules that bind the agent's payment authority. |
| `hitl_escalation` | MUST-if-delegated | Object declaring the human-in-the-loop escalation surface: `{above_amount, currency, contact_uri}` — relying parties holding a cart that exceeds `above_amount` MUST trigger the contact_uri before settling. |

`tnzo-native` is the reference-implementation settlement channel (TNZO on Tenzro Network per TNIP-017); the other protocols are interoperability profiles per TNIP-018 (Tempo), TNIP-019 (Canton), TNIP-020 (EVM/AP2/x402), TNIP-021 (Solana), and TNIP-022 (x402 normative profile). An AgentCard MAY publish multiple `payments[]` entries; relying parties choose the protocol matching their settlement context.

The presence of a `payments` entry is normative: a relying party that finds a payable surface without a corresponding `payments[]` entry MUST refuse to transact and MUST surface a structured `missing_payment_endpoint` error to its caller. This requirement closes the HTTP/1.0 omission that left payments outside the wire envelope (see paper §2.1).

### 4.3 Resolution

A Resolver is a stateless service that takes a DID and returns an AgentCard. The Resolver:

- MUST accept any DID matching `did:<method>:<id>` where `<method>` is one of: `tn`, `web`, `key`, or any blockchain DID method registered with the W3C DID Specification Registries.
- MUST perform the method-specific resolution as defined by the DID method specification.
- For `did:tn:`, MUST resolve via one of: (a) HTTP GET to `https://<authority>/.well-known/tn/agent-card/<id>`, where `<authority>` is the issuer-of-record domain published in the DID's metadata; or (b) a content-addressed retrieval against an OAN Mesh node that has the card pinned.
- For `did:web:<domain>:<path>`, MUST resolve via HTTP GET to `https://<domain>/.well-known/tn/agent-card/<path>` (with `:` replaced by `/` per `did:web` rules), with fallback to `https://<domain>/.well-known/agent-card.json` for A2A-compatible cards.
- For `did:key:<base58>`, MUST construct a self-asserted AgentCard from the key bits and any additional fields published by the DID controller.
- MUST verify the AgentCard signature against one of the keys listed in `verification_methods` and referenced from `authentication`.
- MUST reject AgentCards whose `expires_at` is in the past relative to a clock skew tolerance of 60 seconds.
- MUST reject AgentCards whose JSON does not validate against `spec/wire/agent-card.schema.json`.
- MUST surface signature failure, schema failure, and expiration as distinct error codes.

The Resolver MUST NOT mutate the AgentCard. The Resolver MUST NOT inject fields. The AgentCard the publisher signed is the AgentCard the client receives, byte-for-byte after JCS canonicalization.

### 4.4 Caching

A client MAY cache a resolved AgentCard until `expires_at`. Caching MUST NOT extend beyond `expires_at`. Caching of failed resolutions MUST be bounded (RECOMMENDED: 60 seconds for transient failures, 0 seconds for signature failures).

A resolver MAY publish HTTP cache headers (`Cache-Control`, `ETag`) consistent with the AgentCard's `expires_at`. Clients SHOULD honor these headers but MUST NOT cache past `expires_at`.

### 4.5 Revocation

A publisher MAY revoke an AgentCard before `expires_at` by issuing a new AgentCard with a higher `version` and a `revoked: true` field. Resolvers MUST treat the highest-versioned card as authoritative and MUST refuse to return a revoked card except as part of a negative-result response.

Publisher revocation is distinct from data-subject redaction. A data subject (per the GDPR Art. 17 / EU AI Act Art. 10 path) MAY request that personal data referenced from an AgentCard or its dependent records be redacted. Subject-initiated redaction propagates through TNIP-006 with `revocation_evidence.initiator=subject`; receivers MUST honor it even when the publisher disagrees (see `gap-analysis-2026-05` M3).

### 4.6 Vendor neutrality (normative)

The Resolver MUST NOT structurally privilege any single DID method beyond the protocol's preferred method (`did:tn:`). An implementation that resolves only `did:tn:` is non-conformant. An implementation that resolves only DIDs from a single chain is non-conformant.

### 4.7 Account migration

An agent MAY migrate its identity from one DID to another (e.g., from `did:web:acme.com` to `did:tn:...`, or from one chain to another). Migration semantics:

- The successor AgentCard MUST set `migrated_from` to the predecessor DID and MUST include a co-signature from the predecessor key in `signature.coSigners[]` (an extension to the signature object). The co-signature attests that the predecessor authorizes the migration.
- The predecessor AgentCard MUST publish a final card with `migrated_to` set to the successor DID and `revoked: true`. Resolvers following old references find the migration pointer and re-resolve to the successor.
- The successor's `also_known_as[]` MUST contain the predecessor DID for at least 90 days after migration. Long-lived references continue to resolve.

A handle (per TNIP-007) survives migration: re-bind the handle to the successor DID at the appropriate root. Clients caching the old `(handle, did)` pair detect the change via the migration pointer.

This addresses `gap-analysis-2026-05` M2; without account migration, agents are domain-locked, violating "permissionless participation."

### 4.8 Selective disclosure

An AgentCard MAY be served as a `RedactedAgentCard` per TNIP-010 §4.3, exposing only fields authorized for the requester. A resolver supporting redaction MUST honor the `Accept` header content-type negotiation defined there.

### 4.9 Audit log

An AgentCard MAY publish an `audit_log` field pointing at a tamper-evident transparency log (Sigstore Rekor, Certificate-Transparency-style Merkle log, or equivalent). The log records the agent's significant actions; clients MAY verify that an action they observed is included in the log. This addresses `gap-analysis-2026-05` M6 and is required for EU AI Act Art. 12 high-risk-system audit trails.

The `audit_log.format` field declares the log format (e.g., `rekor-v1`, `ct-rfc6962`, `aleph`). The `retention` field declares the log's retention horizon in ISO 8601 duration form.

## 5. Wire format

The AgentCard JSON Schema is at `spec/wire/agent-card.schema.json`. The schema is normative; this section is illustrative.

```json
{
  "did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "version": 7,
  "issued_at": "2026-05-01T00:00:00Z",
  "expires_at": "2026-08-01T00:00:00Z",
  "verification_methods": [
    {
      "id": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1",
      "type": "Ed25519VerificationKey2020",
      "controller": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
      "publicKeyMultibase": "z6MkpTHR8VNsBxYAAWHut2Geadd9jSwuBV8xRoAnwWsdvktH"
    }
  ],
  "authentication": ["did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1"],
  "transports": [
    {"protocol": "mcp", "url": "https://agent.example.com/mcp"},
    {"protocol": "a2a", "url": "https://agent.example.com/a2a"}
  ],
  "payments": [
    {"protocol": "x402", "url": "https://agent.example.com/x402"},
    {"protocol": "ap2", "url": "https://agent.example.com/ap2"}
  ],
  "skills": "https://agent.example.com/skills/manifest.toml",
  "mesh_pointers": [
    {"hash": "sha256-3b1e4a8b9a1fc1f4a8d03b1ec1f4a8d03b1e4a8b9a1fc1f4a8d03b1e4a8b9a1f", "node_hint": "did:tn:meshnode-42"}
  ],
  "validation_refs": [
    {"chain": "ethereum:1", "registry": "0x...erc8004-validation"}
  ],
  "signature": {
    "type": "Ed25519Signature2020",
    "created": "2026-05-01T00:00:00Z",
    "verificationMethod": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1",
    "proofValue": "z3kBQ4..."
  }
}
```

## 6. Security considerations

**Signature forgery.** An adversary who obtains a publisher's private key can forge AgentCards. Mitigation: publishers MUST use hardware-backed key storage (TEE / HSM) where available. The spec does not mandate hardware keys but Mesh and Validation MAY refuse cards from publishers without hardware-backed signatures.

**Expired-card replay.** An adversary may replay an expired card to a stale resolver. Mitigation: clients MUST honor `expires_at` and MUST reject cards past expiration with a 60-second skew tolerance.

**Resolver-as-MITM.** A malicious resolver may serve forged cards to a trusting client. Mitigation: the AgentCard signature is verified against keys named in the card itself (self-asserted) and against the DID method's authoritative resolution path (e.g., for `did:web`, the keys are published at the same well-known path). A resolver MUST NOT alter or substitute keys.

**Denial-of-service via large cards.** AgentCards are bounded: implementations MUST reject cards larger than 64 KB. Cards approaching this bound SHOULD use Mesh pointers to externalize bulk data (skill bundles, validation history).

**DID method downgrade.** An adversary may direct resolution to a weaker DID method (e.g., `did:key` from a `did:tn:` controller). Mitigation: clients MUST honor the DID method named in the resolution request and MUST NOT silently substitute a different method.

**TLS termination.** AgentCards resolved over HTTP MUST be retrieved over TLS 1.3 or later. Plain-HTTP retrieval is non-conformant.

## 7. Implementation notes

A reference Resolver implementation in Rust is at `reference/resolver-cli/`. It is approximately 1,500 lines including DID method adapters, JCS canonicalization, and Ed25519 signature verification. A second implementation in Go or TypeScript is encouraged.

For `did:web`, the `:` → `/` substitution is per the W3C `did:web` spec. Implementations MUST consult the `did:web` specification directly; OAN does not redefine `did:web` resolution.

For `did:key`, the AgentCard is necessarily minimal because the DID controller has no domain at which to publish a fuller card. A `did:key` AgentCard is acceptable for first contact but agents that intend to be reached at scale SHOULD migrate to `did:tn:`, `did:web`, or a blockchain DID method.

The AgentCard schema is intentionally extensible; implementations MAY add fields under an `extensions` namespace. Unknown fields MUST be preserved across re-publish (a resolver passing a card to a Mesh node MUST NOT strip extensions).

## 8. References

### 8.1 Normative

- W3C. *Decentralized Identifiers (DIDs) v1.0.* W3C Recommendation, 2022.
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- W3C. *did:web Method Specification.*
- W3C. *did:key Method Specification.*

### 8.2 Informative

- IETF DNSOP. *ANS (Agent Naming Service)* draft. OWASP, 2026.
- IETF DNSOP. *DNS-AID (DNS for AI Discovery)* draft. Infoblox, 2026.
- IETF DNSOP. *AgentDNS* draft. China Telecom, 2026.
- IETF. *RFC 9460: Service Binding and Parameter Specification via the DNS (SVCB and HTTPS Resource Records).* 2023.
- Anthropic. *Model Context Protocol Specification.*
- Linux Foundation. *Agent-to-Agent Protocol.*
- Ethereum. *ERC-8004: Trustless Agents.* Mainnet 2026-01-29.
