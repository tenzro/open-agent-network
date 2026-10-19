# OAN Integration: Tenzro Network

**Status:** Informational.

## 1. Pointer

The detailed Tenzro mapping lives at `implementations/tenzro.md`. This file is a short integration-oriented summary; the full per-spec mapping is in the implementation document.

## 2. Why Tenzro

Tenzro Network is the reference implementation of OAN. Its protocol covers identity (TDIP, for TNIP-001 and TNIP-012), delegation (TNIP-013), storage (TNIP-003), validation (TEE and ZK, TNIP-005), verifiable inference routing (TNIP-008) and the Tenzro binding (TNIP-017), with the EVM, Solana and x402 bindings (TNIP-020, TNIP-021, TNIP-022) reached through its bridge and payment layers. Skills, memory, knowledge and marketplaces (TNIP-002, TNIP-009, TNIP-014, TNIP-015) are built by applications on the network rather than by the protocol. Discover and Federation (TNIP-004, TNIP-006) are planned. Tenzro is one valid implementation among many; nothing in the OAN specs privileges Tenzro.

## 3. Adoption posture

Tenzro emits OAN-conformant wire formats alongside its native formats in three steps:

- **Wave 1 (read-only):** Tenzro publishes AgentCard, MeshNodeCard, IndexCard, and ValidationRecord at OAN-conformant well-known URIs. Clients querying Tenzro see OAN-shaped responses without changes to Tenzro's internal data model.
- **Wave 2 (federation push):** Tenzro publishes a RegistryManifest and feed endpoint per TNIP-006. Other registries can pull from Tenzro and treat it as a peer in the federation graph.
- **Wave 3 (federation pull):** Tenzro subscribes to MCP Registry and AGNTCY Agent Directory feeds, mirroring their entries into Tenzro's local index. Tenzro becomes a federation aggregator.

## 4. Minimal conformance set

For a Tenzro deployment to claim OAN conformance, the following must be true:

- AgentCards published at `/.well-known/tn/agent-card.json` per TNIP-001 §4.6.
- MeshNodeCard published per TNIP-003 §4.1.
- ValidationRecords from `ZkCommitmentRegistry` and TEE attestation paths emit OAN-shaped JSON envelopes per TNIP-005 §4.2.
- The Tenzro AgentCard signature validates under JCS canonicalization per RFC 8785.

## 5. References

- `implementations/tenzro.md` — full mapping.
- Tenzro Network repo: <https://github.com/tenzro/tenzro-network>.
- TNIP-001 through TNIP-022 in `spec/`.
