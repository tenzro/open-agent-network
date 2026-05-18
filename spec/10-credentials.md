# TNIP-010: OAN Credentials Profile

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Credentials Profile constrains how W3C Verifiable Credentials Data Model 2.0 (VCDM 2.0), SD-JWT VC, OID4VC/VP, and BBS+ derived proofs are used by OAN agents. The profile specifies a minimum set of cryptographic primitives, a canonical AgentCard claim schema for credential-bound capabilities, and a selective-disclosure mechanism that lets an AgentCard expose a redacted view to an authorized counterparty without leaking unrelated fields. The profile composes with TNIP-001 (the AgentCard's `verification_methods` and `authentication`) and TNIP-008 (a ProviderCard MAY require a credential to access certain models, e.g., HIPAA-bound inference). The profile does not invent credential cryptography; it picks specific draft revisions and mandates conforming use.

## 3. Motivation

Many regulated agent deployments need credential-bound interactions: a healthcare agent that may only serve verified-clinician requesters; a financial agent that requires a verified-KYC counterparty before settlement; an EU-regulated AI deployment that must present a verifiable AI-Act conformity assertion. Today these are bolted on with proprietary auth schemes. The W3C VC ecosystem provides the right primitives — VCDM 2.0, SD-JWT VC, OID4VC/VP, BBS+ — but no agent-web specification picks a profile.

OAN Credentials Profile picks the profile. Implementations conforming to the profile interoperate; the profile is intentionally narrow.

This spec also addresses gap-analysis-2026-05 M4: selective-disclosure AgentCards. An AgentCard today is fully public; a regulated agent has no way to expose `transports[]` to authorized counterparties while keeping `validation_refs[]` private. SD-JWT and BBS+ derived proofs solve this; this spec specifies how.

## 4. Specification

### 4.1 Cryptographic profile

A conforming implementation MUST support, at minimum:

- **VCDM 2.0** as the data model. VCDM 1.1 is permitted for backward compatibility but new credentials SHOULD use 2.0.
- **Data Integrity Proofs** with the `eddsa-jcs-2022` cryptosuite (Ed25519 over JCS-canonicalized payloads).
- **SD-JWT VC** per the IETF OAuth WG draft (`draft-ietf-oauth-sd-jwt-vc`) [VERIFY current revision], using `ES256` or `EdDSA` for signing.
- **BBS+ Cryptosuite for Data Integrity** per the W3C VC Data Integrity 2.0 working draft, for unlinkable selective disclosure.

Implementations MAY add support for COSE Sign1 / CWT-based VCs, JsonWebSignature2020, or JWS-based JWT VCs. Accepting an unsupported credential format is non-conformant.

### 4.2 The AgentCard credential claim

An AgentCard MAY carry a top-level `credentials[]` array (added as an extension to `spec/wire/agent-card.schema.json`):

| Field | Required | Description |
|---|---|---|
| `type` | MUST | Credential type URI (e.g., `https://www.w3.org/2018/credentials#VerifiableCredential`). |
| `format` | MUST | One of `vcdm-2.0-data-integrity`, `sd-jwt-vc`, `mso-mdoc`, `jwt-vc`. |
| `value` | MUST | The credential payload (or a Mesh CID pointing to it for size). |
| `issuer_did` | MUST | DID of the credential issuer (resolves via TNIP-001). |
| `purpose` | MAY | Free-form purpose tag (e.g., `kyc`, `clinician-verified`, `eu-ai-act-conformity`). |
| `expires_at` | MAY | ISO 8601 UTC. |
| `status_list_2021_uri` | MAY | URI of a Bitstring Status List 2021 entry for revocation. |

A counterparty MUST verify the credential signature against the `issuer_did`'s AgentCard, MUST check status (when `status_list_2021_uri` is present), and MUST check expiry.

### 4.3 Selective disclosure

A `RedactedAgentCard` is a derived presentation of an AgentCard with a subset of fields, verifiable against the original signing key without revealing redacted fields.

Two mechanisms are supported:

1. **SD-JWT-mediated.** The AgentCard is issued as an SD-JWT VC where each top-level field is a separately-disclosable element. A presenter discloses only the requested fields. Verifier recomputes the SD-JWT digest against the issuer's signature.
2. **BBS+ derived proof.** The AgentCard is signed with the BBS+ cryptosuite as a list of statements (one per field). A presenter generates a derived proof revealing only the requested statements. Verifier checks the derived proof against the issuer's BBS+ public key.

Both mechanisms MUST disclose at minimum: `did`, `version`, `issued_at`, and `expires_at`. Other fields are at the presenter's discretion (subject to verifier policy).

A `RedactedAgentCard` carries a `disclosure_proof` field containing the SD-JWT KB-JWT (key-binding JWT) or the BBS+ derived proof. The full schema is at `spec/wire/redacted-agent-card.schema.json`.

### 4.4 Composition with TNIP-001 (Resolver)

An TNIP-001 Resolver MAY return either a full AgentCard or a RedactedAgentCard, depending on the requester's authorization. A resolver that supports redaction MUST:

- Negotiate via the HTTP `Accept` header: `application/vnd.oan.agent-card+json` for full, `application/vnd.oan.redacted-agent-card+json` for redacted.
- Accept a `disclosure_request` body or query param indicating which fields are requested.
- Return only fields authorized for the requester.

A resolver that does not support redaction returns the full AgentCard regardless. This is conformant for public agents but not for regulated agents.

### 4.5 Composition with TNIP-008 (Compute)

A `ProviderCard` MAY declare a `credential_requirements[]` array of credential types required to invoke specific models. An invocation lacking a matching credential MUST be refused at the transport layer (HTTP 401 with a `WWW-Authenticate: VC` challenge per OID4VP).

Example:

```json
"models": [
  {
    "model_id": "med-llm-clinician-only",
    "credential_requirements": [
      {"type": "https://example.org/clinician-credential", "issuer_trust": ["did:web:nhs.uk"]}
    ]
  }
]
```

The `issuer_trust[]` is a non-empty allowlist of issuer DIDs whose credentials are accepted. The provider MAY accept credentials from any of the listed issuers.

### 4.6 OID4VC / OID4VP

For agent-to-agent or agent-to-user credential issuance and presentation, OAN agents SHOULD use OID4VC (issuance) and OID4VP (presentation). Endpoint paths:

- `/.well-known/openid-credential-issuer` — issuer metadata.
- `/.well-known/openid-credential-verifier` — verifier metadata (when the agent acts as a verifier).
- Authorization Server metadata at `/.well-known/oauth-authorization-server` per RFC 8414.

These coexist with OAN-specific `/.well-known/tn/agent-card.json`. An OAN agent that issues credentials publishes both.

### 4.7 Status and revocation

Credentials MUST support revocation via Bitstring Status List 2021 (W3C). The status list URI is on the credential; the verifier fetches the bitstring, looks up the credential's index, and refuses if revoked.

For high-assurance contexts, additional revocation mechanisms (CRL, OCSP-equivalent) MAY be advertised in extensions; the protocol does not require them.

### 4.8 Vendor neutrality (normative)

The profile picks specific cryptosuites and credential formats; this is intentional. Vendor neutrality is preserved at the data-model layer (VCDM 2.0 is W3C-standard, multi-vendor) and at the issuer layer (any DID-bearing entity may issue).

The profile MUST NOT restrict issuance to a specific organization or jurisdiction. Any issuer DID may produce credentials; verifiers' acceptance is a policy decision per application.

## 5. Wire format

Schemas at:
- `spec/wire/redacted-agent-card.schema.json`

Reuses:
- `spec/wire/agent-card.schema.json` — `credentials[]` field (extension).

External references:
- W3C VCDM 2.0: https://www.w3.org/TR/vc-data-model-2.0/ [VERIFY]
- W3C VC Data Integrity 2.0: https://www.w3.org/TR/vc-data-integrity/ [VERIFY]
- IETF SD-JWT VC: https://datatracker.ietf.org/doc/draft-ietf-oauth-sd-jwt-vc/ [VERIFY]
- W3C Bitstring Status List: https://www.w3.org/TR/vc-bitstring-status-list/ [VERIFY]
- OID4VC: https://openid.net/specs/openid-4-verifiable-credential-issuance-1_0.html [VERIFY]
- OID4VP: https://openid.net/specs/openid-4-verifiable-presentations-1_0.html [VERIFY]

## 6. Security considerations

**Issuer trust.** Verifiers MUST validate the credential signature against the issuer's published key (resolved via TNIP-001). Issuer-DID compromise compromises all credentials issued by that DID.

**Holder binding.** A credential issued to one DID MUST NOT be re-presented by another. Mitigation: SD-JWT KB-JWT and BBS+ derived proofs both bind to the holder's signing key.

**Replay across verifiers.** A presentation captured by one verifier replayed against another. Mitigation: OID4VP audience and nonce binding per the spec.

**Selective-disclosure under-disclosure.** A presenter discloses too few fields for the verifier's policy. Mitigation: verifiers reject; the protocol surfaces what was disclosed via the `disclosure_proof`.

**Status-list privacy.** A status list of size N reveals approximate population. Mitigation: status lists are intentionally large (default 131,072 entries in VCDM 2.0 status list); padding privacy applies.

**Linkability.** SD-JWT presentations are linkable across verifiers (same signature). BBS+ derived proofs are unlinkable. Use BBS+ for high-privacy requirements.

**Issuer metadata exfiltration.** A revealed issuer DID may identify a user's affiliation. Mitigation: issuer DIDs MAY be group DIDs; per-credential issuer pseudonyms are out of scope.

**Long-lived credentials.** A credential with `expires_at` years in the future combined with weak revocation is a persistent risk. Mitigation: §4.7; verifiers MUST check status.

## 7. Implementation notes

A minimum-viable VC issuer/verifier pair uses one of the existing libraries:

- TypeScript: `digitalbazaar/vc`, `transmute-industries/verifiable-data`.
- Rust: `ssi` (Spruce Systems), `iota-identity`.
- Python: `aries-cloudagent`, `didkit`.

For SD-JWT VC, `oauth-wg/draft-ietf-oauth-sd-jwt-vc` reference implementations exist in TypeScript (`@sd-jwt/core`), Rust (`sd-jwt-rs`), and Python.

For BBS+, the cryptosuite is newer; reference implementations include `mattrglobal/bbs-signatures` and `digitalbazaar/bbs-signatures`. Implementations SHOULD prefer the cryptosuite when unlinkable selective disclosure is required.

For the OAN redacted-card flow, the simplest implementation issues the AgentCard as an SD-JWT VC at publish time and serves redacted views by selectively disclosing per-request. A BBS+ implementation defers proof generation to disclosure time.

The reference Tenzro implementation issues VCs from the `tenzro-identity::IdentityRegistry` precompile. Other implementations (a Spruce Systems issuer service, a self-issued issuer) are encouraged.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174.*
- W3C. *Verifiable Credentials Data Model 2.0.*
- W3C. *VC Data Integrity 2.0.*
- IETF. *draft-ietf-oauth-sd-jwt-vc* [VERIFY revision].
- W3C. *Bitstring Status List 2021.*
- TNIP-001 OAN Resolver.

### 8.2 Informative

- OpenID Foundation. *OpenID for Verifiable Credential Issuance (OID4VC).*
- OpenID Foundation. *OpenID for Verifiable Presentations (OID4VP).*
- W3C. *VC Bitstring Status List.*
- IETF. *RFC 8414: OAuth 2.0 Authorization Server Metadata.*
- ISO/IEC 18013-5. *Mobile driving licence (mDL) data model.* (Reference for mso-mdoc.)
- IETF. *RFC 9396: OAuth 2.0 Rich Authorization Requests.*
- EU. *eIDAS 2.0 Regulation.*
- EU. *Digital Identity Wallet Architecture Reference Framework.*
