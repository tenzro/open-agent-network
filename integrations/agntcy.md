# OAN Integration: AGNTCY Agent Directory

**Status:** Informational.

## 1. Why AGNTCY

AGNTCY (Cisco) operates an Agent Directory at <https://agntcy.org> with a substantial agent catalog covering enterprise integration scenarios. AGNTCY's directory format is its own; bridging to OAN requires a translation layer.

## 2. Per-spec mapping

### 2.1 TNIP-001 (Resolver)

AGNTCY's directory entries describe agents with capabilities, transports, and operational metadata. The mapping:

| OAN AgentCard field | AGNTCY source |
|---|---|
| `id` | AGNTCY agent ID (projected as `did:web:<host>` or `did:agntcy:<id>` if a method is registered). |
| `version` | AGNTCY agent version. |
| `transports[]` | AGNTCY's transport entries, projected per OAN transport types (mcp, a2a, http). |
| `skills[]` | AGNTCY capability descriptions, projected to OAN skill summaries. |
| `signature` | New — AGNTCY does not currently require a detached signature on directory entries. The signature MUST be added at projection time, signed by the AGNTCY operator. |

### 2.2 TNIP-006 (Federation)

AGNTCY → OAN federation:

- AGNTCY operates as a federation publisher. Its directory becomes a RegistryManifest.
- Each AGNTCY directory entry becomes an `agent_card` FeedEntry.
- AGNTCY's update API (additions, modifications, removals) drives the feed's append-only log.
- The `entry_signature` is the AGNTCY operator's signature; OAN preserves it byte-for-byte.

## 3. Adoption path

### 3.1 Mechanical translation

- AGNTCY directory entry → OAN AgentCard projector. ~400 lines (AGNTCY's directory schema is broader than OAN's; some fields go to extensions).
- AGNTCY directory → OAN RegistryManifest publisher. ~800 lines.

### 3.2 New code

- A bidirectional federation participant: AGNTCY pulls from OAN peers (Tenzro, MCP Registry, others) and merges into AGNTCY's directory under its mirror policy. AGNTCY's mirror policy (license, content) becomes the documented `mirror_policy` field on its RegistryManifest.

## 4. Minimal conformance set

For OAN-conformant AGNTCY publication:

- A RegistryManifest at `https://agntcy.org/.well-known/tn/registry-manifest.json` describing the AGNTCY corpus.
- A feed endpoint emitting `application/json-seq`.
- AgentCards (one per AGNTCY entry) accessible via the `pull_endpoint`.
- Documented `inclusion_criteria` and `mirror_policy`.

## 5. References

- AGNTCY (Cisco) Agent Directory.
- TNIP-001 OAN Resolver.
- TNIP-006 OAN Federation.
