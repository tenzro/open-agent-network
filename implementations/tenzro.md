# Tenzro Network as an OAN Reference Implementation

**Status:** Informational.
**Editor:** Tenzro Foundation editorial board.

## 1. Purpose

This document maps Tenzro Network, the reference implementation, onto the OAN specifications. It is informational, not normative: the OAN specs are the authority, and Tenzro is one conformant implementation among any number of others.

The Tenzro Network repository keeps its side of the mapping in [`docs/oan-conformance.md`](https://github.com/tenzro/tenzro-network/blob/main/docs/oan-conformance.md). When the two disagree about what the Tenzro code does, the Tenzro repository is right and this file is corrected.

## 2. What the protocol covers

Tenzro keeps a deliberately small protocol: consensus, value, identity, delegation, verification and the serving roles of its nodes. Anything an application can build over that public surface (agent runtimes, skill and tool registries, memory, knowledge and marketplaces) is built by applications on the network, not by the protocol. The mapping below follows that line.

### Substrate

| TNIP | Spec | Tenzro Network |
|---|---|---|
| TNIP-001 | Resolver: DIDs and AgentCards | `tenzro-identity` (TDIP) |
| TNIP-002 | Skills: portable skill manifests | Applications on the network; not part of the protocol |
| TNIP-003 | Mesh: content-addressed paid hosting | `tenzro-storage` |
| TNIP-004 | Discover: conversational discovery | Planned |
| TNIP-005 | Validation: TEE, ZK, optimistic, restaked | `tenzro-tee`, `tenzro-zk` |
| TNIP-006 | Federation: cross-registry mirror | Planned |

### Composition

| TNIP | Spec | Tenzro Network |
|---|---|---|
| TNIP-007 | Handles | Planned |
| TNIP-008 | Compute: verifiable inference routing | `tenzro-model` inference router |
| TNIP-009 | Memory | Applications on the network; not part of the protocol |
| TNIP-010 | Credentials | `tenzro-identity` |
| TNIP-011 | Auth: delegated authority | `tenzro-identity` delegation |

### Identity

| TNIP | Spec | Tenzro Network |
|---|---|---|
| TNIP-012 | Identity: guardian and agent hierarchy, hardware-bound custody | `tenzro-identity` (TDIP); keys live only in passkeys, TPM 2.0 or secure enclaves |
| TNIP-013 | Delegation: spending policies, approvals, lifecycle | `tenzro-identity` delegation scopes and Terms |
| TNIP-014 | Knowledge | Applications on the network; not part of the protocol |
| TNIP-015 | Marketplace | Applications on the network; not part of the protocol |
| TNIP-016 | Consensus among agents | Applications on the network; not part of the protocol |
| TNIP-017 | Tenzro Binding | `tenzro-node` |
| TNIP-018 | Tempo Binding | `tenzro-payments` |
| TNIP-019 | Canton Binding | Not implemented |
| TNIP-020 | EVM Binding: ERC-8004 identity on EVM | `tenzro-identity` ERC-8004 mirror |
| TNIP-021 | Solana Binding | `tenzro-bridge` Solana adapter |
| TNIP-022 | x402 Binding | `tenzro-payments` x402 |

## 3. Conformance

A Tenzro Network deployment claims OAN conformance when:

1. AgentCards are published at `/.well-known/tn/agent-card.json` with JCS-canonicalized signatures (TNIP-001).
2. MeshNodeCards are published (TNIP-003 §4.1).
3. Validation records from the ZK and TEE paths are emitted as OAN-shaped JSON envelopes (TNIP-005 §4.2).
4. AgentCard signatures validate under JCS (RFC 8785).

Where Tenzro stands today:

| Criterion | State |
|---|---|
| 1. Card at `/.well-known/tn/agent-card.json` | Not met. A node serves its A2A agent card at `/.well-known/agent-card.json`; nothing is served at the `tn/` path yet. |
| 2. MeshNodeCards | Not yet verified. |
| 3. OAN-shaped validation records | Not yet verified. |
| 4. Card signatures under JCS | Met. The card carries detached ES256 JWS signatures over its RFC 8785 canonical form, made by the operator's bound signer. A node without an operator identity serves no card. |

## 4. Adoption path

Tenzro adopts the OAN wire formats beside its native ones, in three steps:

- **Read-only publishing.** AgentCards, MeshNodeCards and validation records at OAN well-known locations, projected from Tenzro's native records.
- **Federation push.** A registry manifest and feed (TNIP-006) so other registries can mirror Tenzro.
- **Federation pull.** Tenzro mirrors other registries' feeds into its own index.

## 5. Coordination between repositories

- This repository (`tenzro/open-agent-network`) is the specification authority. `tenzro/tenzro-network` is one implementation.
- The specifications never reach into Tenzro source. This file is the only place the OAN repository describes Tenzro specifics.
- Implementers on other stacks are encouraged to add `implementations/<stack>.md` in the same shape. OAN does not pick a winner; the wire format is the contract.

## 6. References

- OAN overview: `spec/00-overview.md`, and TNIP-001 through TNIP-022 in `spec/`.
- Tenzro Network: <https://github.com/tenzro/tenzro-network>.
