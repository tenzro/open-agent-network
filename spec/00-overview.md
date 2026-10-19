# OAN Specifications — Overview

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.

This document is a non-normative orientation for readers approaching the OAN specification family for the first time. The normative material is in TNIP-001 through TNIP-022.

## How to read OAN specs

Each specification follows the canonical structure:

1. **Status** — Draft | Review | Last Call | Final | Deprecated.
2. **Abstract** — 100-word summary.
3. **Motivation** — why this primitive is needed.
4. **Specification** — normative material in RFC 2119 / RFC 8174 keyword convention. The keywords MUST, MUST NOT, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED, MAY, OPTIONAL are uppercase and carry their RFC 2119 meaning.
5. **Wire format** — JSON Schema or protobuf. The schema is in `spec/wire/`.
6. **Security considerations** — required by IETF I-D conventions.
7. **Implementation notes** — non-normative guidance.
8. **References** — normative + informative.

A claim of "OAN conformance" without naming the spec ID and version is meaningless. An implementation conforms to "TNIP-001 v0.1," not to "OAN."

## The specifications

The OAN family has three tiers: **substrate** (TNIP-001 through TNIP-006), **composition** (TNIP-007 through TNIP-011), and **identity** (TNIP-012 through TNIP-022). Substrate specs define the wire-level primitives; composition specs add discovery, compute, memory, credential, and authorization layers atop the substrate; identity specs define the human-guardian / autonomous-agent identity model and its concrete bindings to participating chains.

### Substrate

| ID | Short name | Layer | Status |
|---|---|---|---|
| TNIP-001 | Resolver | Naming and address resolution | Draft |
| TNIP-002 | Skills | Portable procedural memory | Draft |
| TNIP-003 | Mesh | Decentralized hosting | Draft |
| TNIP-004 | Discover | Conversational discovery | Draft |
| TNIP-005 | Validation | Verifiable agent work | Draft |
| TNIP-006 | Federation | Cross-registry mirror | Draft |

### Composition

| ID | Short name | Layer | Status |
|---|---|---|---|
| TNIP-007 | Handles | Human-readable agent names (the address-bar primitive) | Draft |
| TNIP-008 | Compute | Provider cards for inference and accelerator capacity | Draft |
| TNIP-009 | Memory | Episodic / semantic / procedural / scratchpad memory | Draft |
| TNIP-010 | Credentials | Selective-disclosure profile (VCDM 2.0, SD-JWT VC, BBS+) | Draft |
| TNIP-011 | Auth | Delegated authority (UCAN 1.0 profile) | Draft |

### Identity

| ID | Short name | Layer | Status |
|---|---|---|---|
| TNIP-012 | Identity | Guardian/agent hierarchy, KYC tiers, hardware-bound custody | Draft |
| TNIP-013 | Delegation | Spending policies, HITL approval, lifecycle controls | Draft |
| TNIP-014 | Knowledge | Knowledge graph and social intelligence layer | Draft |
| TNIP-015 | Marketplace | Intelligence marketplace protocol | Draft |
| TNIP-016 | Consensus | Agent coordination and multi-agent consensus | Draft |
| TNIP-017 | Tenzro Binding | Tenzro Network identity + verification layer | Draft |
| TNIP-018 | Tempo Binding | Tempo Network payment layer (TIP-20 USDC, MPP) | Draft |
| TNIP-019 | Canton Binding | Canton Network private settlement (DAML) | Draft |
| TNIP-020 | EVM Binding | ERC-8004 NFT identity registry on EVM chains | Draft |
| TNIP-021 | Solana Binding | R8004 Token-2022 soulbound identity on Solana | Draft |
| TNIP-022 | x402 Binding | x402 micropayment protocol binding | Draft |

The specs are independently versionable and independently implementable. A conformant implementation may cover any subset; the registry in `implementations/` records which subsets each known implementation has reached.

The split between Discover (TNIP-004) and Handles (TNIP-007) is deliberate. Handles answer "I know who I want — resolve `alice@dns.example.com` to a DID." Discover answers "describe what I need — return a ranked list of agents that match." Both primitives are agent-web-native; neither subsumes the other. Handles are the address-bar primitive; Discover is the search-engine primitive.

## Layering

OAN does not redefine transport. Two existing standards carry agent messages:

- **MCP (Model Context Protocol).** Transport between an agent and its tools. Stewarded by the Linux Foundation Agentic AI Foundation.
- **A2A (Agent-to-Agent).** Transport between agents. Stewarded by the Linux Foundation.

OAN layers above MCP/A2A. An OAN AgentCard is compatible with an A2A AgentCard via content-type negotiation — an A2A-only client sees the A2A fields and ignores the OAN extensions; an OAN-aware client sees both.

## What OAN is not

- OAN is not a chain. It does not specify a consensus mechanism, a token, or a ledger. Implementations MAY use a chain (Tenzro Network does); the spec does not require one.
- OAN is not a runtime. It does not specify how agents execute; the runtime is application-level. The spec specifies how runtimes are named, found, hosted, paid, and verified.
- OAN is not a marketplace. Discover (TNIP-004) provides the query interface; pricing, availability, and matching are application-level. The spec specifies how discovery results are formatted and signed, not how pricing is set.
- OAN is not a registry. Federation (TNIP-006) provides the mirroring protocol between registries; OAN does not operate a canonical registry. Anyone may operate one.

## Vendor neutrality invariants

Every wire-level identifier in OAN is vendor-neutral. The following are wire-level and MUST NOT carry a vendor name:

- DID method names (`did:tn:` is the protocol's preferred method; adapter resolution is mandatory).
- Gossip topic names (the `tn/*` namespace).
- Well-known URI paths (`/.well-known/tn/*`).
- JSON Schema field names.
- Protobuf message names.
- File extensions and manifest format identifiers.

Implementation namespaces (Rust crate names, RPC method names, internal module names) MAY carry a vendor name. The wire MUST NOT.

## Status flow

A TNIP progresses through the following stages. The identifier is stable across stages — `TNIP-NNN` refers to the same document whether it is Draft or Final. The `Status` field in the document header indicates the current stage.

| Status | Meaning |
|---|---|
| Draft | Initial proposal. Open for substantive change. |
| Review | Editorial review complete. Open for community comment. |
| Last Call | Final review window. Substantive change requires consensus. |
| Final | Ratified. Substantive change requires a successor TNIP. |
| Deprecated | Superseded or withdrawn. Should not be implemented in new work. |

Promotion from Draft to Review requires editorial-board acknowledgement.

Promotion from Review to Last Call requires:
- Conformance test suite published at `spec/conformance/<spec-id>/`.
- Two independent implementations passing the suite.
- 14-day public comment window with no unaddressed substantive objections.

Promotion from Last Call to Final requires:
- Three independent implementations in production.
- A 30-day public comment window.
- Editor consensus.

## Conformance

An implementation that passes the conformance suite for a spec at a specific version is listed in `implementations/<impl>.md` as conformant to that spec at that version. Conformance is per-spec and per-version, not aggregate.

## Reference

For background, read `papers/open-agent-network.md` first; it is the foundational paper that motivates the specs.
