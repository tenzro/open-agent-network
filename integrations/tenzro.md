# OAN Integration: Tenzro Network

**Status:** Informational.

## 1. Pointer

The detailed Tenzro mapping lives at `implementations/tenzro.md`. This file is a short integration-oriented summary; the full per-spec mapping is in the implementation document.

## 2. Why Tenzro

Tenzro Network is the full-stack reference implementation of OAN. It covers the substrate end-to-end: identity (TDIP, satisfying TNIP-001 and TNIP-012), skills (Agent Kit, TNIP-002), Mesh (storage layer, TNIP-003), Discover (planned, substrate exists, TNIP-004), Validation (TEE + ZK + commitment registry, TNIP-005), and Federation (planned, TNIP-006), and provides the reference binding for the Tenzro tier (TNIP-017) along with native support for the composition layer (TNIP-007..011) and the identity tier (TNIP-012..016, TNIP-022). The remaining bindings (TNIP-018 Tempo, TNIP-019 Canton, TNIP-020 EVM, TNIP-021 Solana) are wired through the bridge and multi-VM subsystems. Tenzro is one valid implementation among many; nothing in the OAN specs privileges Tenzro.

## 3. Adoption posture

Tenzro is being upgraded to emit OAN-conformant wire formats alongside its native formats during 2026. The adoption path:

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
