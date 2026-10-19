---
title: "Open Agent Network Handles: Human-Readable Names for Autonomous Agents"
abbrev: "OAN Handles"
docname: draft-tenzro-network-handles-00
category: std
date: 2026-05
ipr: trust200902
area: Applications and Real-Time
workgroup: Independent Submission
keyword:
  - agents
  - decentralized identifiers
  - naming
  - agent web
stand_alone: yes
pi: [toc, sortrefs, symrefs]
author:
  -
    ins: Tenzro Foundation Editorial Board
    name: Tenzro Foundation Editorial Board
    organization: Tenzro Foundation
    email: standards@tenzro.com
normative:
  RFC2119:
  RFC8174:
  RFC8785:
  RFC9460:
    title: "Service Binding and Parameter Specification via the DNS (SVCB and HTTPS Resource Records)"
    target: https://www.rfc-editor.org/rfc/rfc9460
  W3C-DID:
    title: "Decentralized Identifiers (DIDs) v1.0"
    target: https://www.w3.org/TR/did-core/
    date: 2022
informative:
  RFC1035:
  RFC5891:
    title: "Internationalized Domain Names in Applications (IDNA): Protocol"
    target: https://www.rfc-editor.org/rfc/rfc5891
  TNIP-001:
    title: "OAN Resolver"
    target: https://github.com/tenzro/open-agent-network/blob/main/spec/01-resolver.md
  TNIP-007:
    title: "OAN Handles"
    target: https://github.com/tenzro/open-agent-network/blob/main/spec/07-handles.md
  EIP-137:
    title: "Ethereum Domain Name Service (ENS)"
    target: https://eips.ethereum.org/EIPS/eip-137
---

# Abstract

This document specifies OAN Handles: a portable human-readable naming layer for autonomous agents. A handle is a string of the form `name@root` where `root` identifies the resolution authority (DNS-rooted, on-chain-rooted, or federation-rooted). A handle resolves to a DID, which in turn resolves to an AgentCard per the OAN Resolver specification. Handles are the address-bar primitive for the agent web; they are distinct from search (Discover, TNIP-004) and bind bidirectionally with AgentCards.

# Status of This Memo

This Internet-Draft is submitted in full conformance with the provisions of BCP 78 and BCP 79.

Internet-Drafts are working documents of the Internet Engineering Task Force (IETF). The list of current Internet-Drafts is at <https://datatracker.ietf.org/drafts/current/>.

Internet-Drafts are draft documents valid for a maximum of six months and may be updated, replaced, or obsoleted by other documents at any time. It is inappropriate to use Internet-Drafts as reference material or to cite them other than as "work in progress."

# Conventions and Definitions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as described in BCP 14 {{RFC2119}} {{RFC8174}} when, and only when, they appear in all capitals.

This document uses the following terms:

- **Handle**: A human-readable agent name of the form `name@root`.
- **Resolution root**: One of `dns`, `chain.<caip-2>`, or a federation root identifier.
- **Handle Registry**: A canonical authority for a given root (a DNS name + SVCB record, an on-chain registry contract, or a federation HandleRootCard).

# Introduction

The OAN Resolver {{TNIP-001}} defines DID-to-AgentCard resolution. DIDs are stable, cryptographic identifiers; they are not human-readable. A user wishing to interact with a specific agent today must paste a DID — a UUID or a multibase-encoded hash. This is the agent-web equivalent of pasting a 128-bit IPv6 address.

DNS solves the analogous problem for the World Wide Web. Multiple solutions exist for the agent web: ENS-style on-chain registries {{EIP-137}}, DID-aware DNS records via SVCB {{RFC9460}}, and federation-managed namespaces. Each has a coherent constituency. This document specifies the wire format that lets all three coexist.

# Handle Syntax

A handle is `name@root` where:

- `name` is a sequence of UTF-8 characters that, after Unicode NFC normalization and IDN A-label conversion {{RFC5891}}, matches the regex `^[a-z0-9](?:[a-z0-9-]{0,62}[a-z0-9])?$`.
- `root` is one of:
  - A DNS name (e.g., `dns.example.com`).
  - `chain.<caip-2>` (e.g., `chain.eip155:1` for Ethereum mainnet).
  - A federation root identifier registered in a HandleRootCard.

Example handles: `alice@dns.example.com`, `bob@chain.eip155:1`, `carol@federation.acme`.

# Resolution

Three resolution roots are normative. A client MUST attempt resolution by the root indicated in the handle.

## DNS-Rooted

A DNS-rooted handle `<name>@<dns-root>` resolves by querying SVCB records {{RFC9460}} at `_oan.<name>.<dns-root>`. The SVCB target is the AgentCard URI; the SVCB parameters MAY include a `did` parameter pinning the DID. Implementations SHOULD prefer SVCB over TXT for new deployments.

A TXT fallback is permitted at the same name with the format `oan-did=did:...`.

## On-Chain-Rooted

A chain-rooted handle `<name>@chain.<caip-2>` resolves by querying a Handle Registry contract on the named chain. The contract maps `name` to a DID via a function `resolve(string name) returns (string did)`. ENS-bridge resolvers MAY satisfy this requirement on `chain.eip155:1`.

## Federation-Rooted

A federation-rooted handle `<name>@<federation-root-id>` resolves by querying a HandleRootCard at a well-known URI. The HandleRootCard MUST list resolution endpoints; clients MAY query any.

# Bidirectional Binding

A handle is authoritative only when the AgentCard it resolves to includes the handle in its `handles[]` array (per {{TNIP-001}}). A handle that resolves to a DID whose AgentCard does not list the handle is non-authoritative — clients SHOULD treat such handles as advisory and warn the user.

# Security Considerations

## Phishing via lookalike names

Unicode confusables permit visual collisions (`раy` vs `pay`). Mitigation: clients MUST apply Unicode TR-39 confusable detection and warn on suspicious handles. Registrars SHOULD enforce homograph-prevention policies in their issuance.

## Root capture

A compromised DNS root, a captured registrar contract, or a captured federation root all enable mass handle substitution. Mitigation: bidirectional binding (above) requires the AgentCard's signature to assert the handle; an attacker capturing the root cannot forge AgentCard signatures.

## Race conditions

Multiple roots may issue handles colliding on `name`. Mitigation: handles are scoped to roots; `alice@dns.example.com` and `alice@chain.eip155:1` are distinct handles for potentially distinct DIDs.

# IANA Considerations

This document requests:

- Registration of the `_oan` SVCB underscored service name per {{RFC9460}}.

No other IANA actions are requested by this document.

# References

## Normative References

- {{RFC2119}}
- {{RFC8174}}
- {{RFC8785}}
- {{RFC9460}}
- {{W3C-DID}}

## Informative References

- {{RFC1035}}
- {{RFC5891}}
- {{TNIP-001}}
- {{TNIP-007}}
- {{EIP-137}}

# Acknowledgments

The OAN protocol family is the work of an open editorial process.
