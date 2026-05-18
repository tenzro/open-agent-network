---
title: "The Open Agent Network Resolver Protocol"
abbrev: "OAN Resolver"
docname: draft-tenzro-network-resolver-00
category: std
date: 2026-05
ipr: trust200902
area: Applications and Real-Time
workgroup: Independent Submission
keyword:
  - agents
  - decentralized identifiers
  - agent web
stand_alone: yes
pi: [toc, sortrefs, symrefs]
author:
  -
    ins: Tenzro Foundation Editorial Board
    name: Tenzro Foundation Editorial Board
    organization: Tenzro Foundation
    email: standards@tenzro.network
normative:
  RFC2119:
  RFC8174:
  RFC8785:
  W3C-DID:
    title: "Decentralized Identifiers (DIDs) v1.0"
    target: https://www.w3.org/TR/did-core/
    date: 2022
informative:
  RFC8615:
  MCP:
    title: "Model Context Protocol Specification"
    target: https://modelcontextprotocol.io
  A2A:
    title: "Agent-to-Agent Protocol"
    target: https://a2aproject.io
---

# Abstract

This document specifies the Open Agent Network (OAN) Resolver protocol. The OAN Resolver provides a name-resolution layer for the agent web: any client given a Decentralized Identifier (DID) for an agent retrieves a signed AgentCard describing the agent's transports, skills, payment endpoints, and validation history. The protocol does not mandate a single registry; multiple parallel registries are explicitly permitted. The AgentCard wire format is a JSON document signed under JCS canonicalization.

This document is one of a six-document family forming the OAN protocol family.

# Status of This Memo

This Internet-Draft is submitted in full conformance with the provisions of BCP 78 and BCP 79.

Internet-Drafts are working documents of the Internet Engineering Task Force (IETF). Note that other groups may also distribute working documents as Internet-Drafts. The list of current Internet-Drafts is at <https://datatracker.ietf.org/drafts/current/>.

Internet-Drafts are draft documents valid for a maximum of six months and may be updated, replaced, or obsoleted by other documents at any time. It is inappropriate to use Internet-Drafts as reference material or to cite them other than as "work in progress."

# Conventions and Definitions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as described in BCP 14 {{RFC2119}} {{RFC8174}} when, and only when, they appear in all capitals.

This document uses the following terms:

- **Agent**: An autonomous software entity with a stable cryptographic identity, identified by a DID.
- **AgentCard**: A signed JSON document describing an agent.
- **DID**: A Decentralized Identifier per {{W3C-DID}}.
- **Resolver**: A function or service that, given a DID, returns the agent's authoritative AgentCard.
- **Authoritative source**: For each DID method, the registry where the AgentCard is canonically stored.

# Introduction

The agent web — the emerging network of autonomous software agents that discover one another, exchange messages, settle payments, and execute work — currently has no portable resolution layer. An agent's name today is whatever an individual platform has assigned it: an account ID on Anthropic's directory, a row in a Postgres database at Smithery, an entry in the MCP Registry, or a smart-contract entry on Ethereum mainnet (ERC-8004). None of these names resolve uniformly across platforms.

The Web of 1995 had the same problem until DNS and HTTP fixed it. The agent web needs the equivalent. This document specifies one piece of that equivalent: the resolver.

The OAN Resolver protocol is intentionally narrow. It does not define how agents communicate (that is the role of MCP {{MCP}} and A2A {{A2A}}). It does not define how agents are paid (that is the role of payment protocols layered above). It defines only how a client, given a DID, retrieves the agent's signed AgentCard.

# DID Methods

An OAN Resolver supports any DID method registered with the W3C DID specification {{W3C-DID}}. The following methods are explicitly recognized:

- `did:tn:` — the OAN-native DID method, defined in this document.
- `did:web:` — DNS-anchored DIDs.
- `did:key:` — self-certifying DIDs from a public key.
- Blockchain-native DID methods (`did:ethr:`, `did:ion:`, `did:tdw:`, `did:tenzro:`, etc.).

A resolver MUST NOT refuse to dereference a DID solely because of the method, provided the method is registered.

## The did:tf method

`did:tn:<id>` where `<id>` is one of:

- A UUIDv4, lowercase, hyphenated.
- A multibase-encoded SHA-256 content hash of the agent's authentication public key, prefixed `z`.

Resolution of `did:tn:` is performed by querying any registry advertising itself as an OAN resolver for the relevant DID. Multiple registries MAY hold the same DID; conflicts are resolved by AgentCard version (highest wins), then signature timestamp.

# AgentCard Format

An AgentCard is a JSON object with the following required fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `id` | string | MUST | The agent's DID. |
| `version` | integer | MUST | Monotonically increasing per update. |
| `issued_at` | string | MUST | RFC 3339 UTC timestamp. |
| `expires_at` | string | MAY | RFC 3339 UTC timestamp; absence means no expiry. |
| `verification_methods` | array | MUST | Public keys for authentication and signing. |
| `authentication` | array | MUST | Subset of verification_methods authorized for signing. |
| `transports` | array | MUST | List of supported transports. |
| `payments` | array | MAY | Payment endpoints per supported protocol. |
| `skills` | array | MAY | Skill manifests this agent declares. |
| `mesh_pointers` | array | MAY | Storage pointers for agent state. |
| `validation_refs` | array | MAY | Recent validation records. |
| `signature` | object | MUST | Detached signature over the JCS-canonicalized card. |

## Canonicalization

Signatures are computed over the AgentCard with the `signature` field removed, canonicalized per {{RFC8785}} (JSON Canonicalization Scheme).

## Signature

The `signature` object has the structure:

```json
{
  "type": "Ed25519Signature2020",
  "created": "2026-05-01T00:00:00Z",
  "verificationMethod": "did:tn:<id>#key-1",
  "proofValue": "<multibase-encoded signature>"
}
```

The signature MUST validate against one of the public keys listed in `verification_methods`, identified by the `verificationMethod` URL fragment.

# Resolution Semantics

A resolver implementation:

- MUST resolve the DID to the AgentCard's authoritative source per the DID method specification.
- MUST verify the signature on the AgentCard before returning it.
- MUST return a verifiable AgentCard or an explicit error.
- MUST NOT silently return a stale AgentCard past `expires_at`.
- MAY cache resolved AgentCards subject to the cache controls specified by the authoritative source.

## Well-Known URI for Self-Hosting

An agent that operates an HTTPS endpoint MAY publish its AgentCard at the well-known URI:

    https://<host>/.well-known/tn/agent-card.json

Per {{RFC8615}}. A client retrieving this URI MUST verify the signature before treating the document as authoritative. The well-known URI is a convenience for self-hosting agents; it is not the only resolution path and does not displace DID method authoritative sources for DIDs not anchored to that host.

# Security Considerations

## Stale AgentCard

A resolver returning an expired AgentCard exposes the client to revoked keys. Resolvers MUST honor `expires_at` and MUST refresh from the authoritative source.

## Key Compromise

When an agent's authentication key is compromised, the agent's DID controller MUST publish an updated AgentCard with new keys and revoke the old keys. The mechanics are DID-method-specific; for `did:tn:` the publication is via any registry advertising the agent.

## Conflicting Registrations

Multiple registries MAY hold the same DID. When two registries return conflicting AgentCards for the same DID and version, the cryptographic signature is the discriminator: only one can be valid. If both signatures verify (e.g., the agent re-signed the same card under different versions), the higher version wins.

## Censorship

A registry MAY refuse to serve a particular AgentCard. Mitigation: an agent's AgentCard is hosted on multiple registries by default; a client SHOULD query at least two independent registries for high-stakes operations.

## Replay

An adversary serves an old AgentCard with valid signatures, intending to roll the agent back to a key the adversary has compromised. Mitigation: the `version` field is monotonic; clients SHOULD reject any AgentCard whose version is lower than a previously observed version for the same DID.

# IANA Considerations

This document requests no IANA actions for the protocol itself. The `did:tn:` method registration is requested separately at the W3C DID specification registries.

The `tn/agent-card+json` MIME type may be requested in a future revision.

# References

## Normative References

- {{RFC2119}}
- {{RFC8174}}
- {{RFC8785}}
- {{W3C-DID}}

## Informative References

- {{RFC8615}}
- {{MCP}}
- {{A2A}}

# Acknowledgments

The OAN protocol family is the work of an open editorial process. Contributors and reviewers are acknowledged in the working group's acknowledgments section.
