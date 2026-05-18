# OAN Integration: Web2 Platforms

**Status:** Informational.

## 1. Why Web2 platforms

Smithery, Glama, PulseMCP, and similar platforms are the most-used MCP-server directories in 2026. They host catalogs of MCP servers but do not federate among themselves and do not produce signed records. Each is a vendor's directory.

OAN provides the missing federation layer. A Web2 platform that adds OAN conformance gains:

- Federated visibility (other registries can pull from it).
- Cryptographically signed entries (clients can verify provenance independent of the platform's database).
- Discovery API that interoperates across platforms.

## 2. Per-spec mapping

### 2.1 TNIP-001 (Resolver)

Each platform already lists servers with names, descriptions, transport URLs, and metadata. The mapping is straightforward:

| OAN AgentCard field | Web2 platform source |
|---|---|
| `id` | Platform's stable server ID, projected as `did:web:<host-of-platform>:<server-id>` or, where the server has its own host, `did:web:<server-host>`. |
| `version` | Platform's version field or last-modified timestamp. |
| `transports[]` | Platform's listed endpoints (typically MCP). |
| `skills[]` | Platform's tool list per server. |
| `signature` | New — most Web2 directories do not currently sign entries. The signature is added at the platform operator's signing key. |

### 2.2 TNIP-002 (Skills)

Many Web2 directories ship per-server tool definitions (Smithery, Glama have rich per-tool metadata). Projection to OAN Skills follows the MCP integration playbook (`integrations/mcp.md`).

### 2.3 TNIP-004 (Discover)

Web2 platforms typically have a search API. Wrapping it in an OAN DiscoverIndexCard:

- The platform publishes an IndexCard at `https://<host>/.well-known/tn/index-card.json`.
- The platform's existing search API becomes the `query_endpoint`.
- The IndexCard's `inclusion_criteria` documents what the platform indexes (e.g., "MCP servers submitted by users with verified accounts").
- The platform MAY support `verifiability=signed` (sign each result) without immediately supporting `verifiability=merkle` (which requires a corpus-root commitment).

### 2.4 TNIP-006 (Federation)

A Web2 platform becomes a federation participant by:

- Publishing a RegistryManifest at `https://<host>/.well-known/tn/registry-manifest.json`.
- Exposing a feed endpoint emitting `application/json-seq` (typically a slim JSON-encoding wrapper around their existing event log).
- Optionally accepting pushes from other registries per its `mirror_policy`.

## 3. Adoption path

### 3.1 Mechanical translation

For each platform:

- Database → AgentCard projector (read-side; platforms continue to write to their existing DB). ~500 lines.
- Search API → DiscoverIndexCard wrapper. ~400 lines.
- RegistryManifest publisher. ~600 lines.

### 3.2 New code

- A signing service on the platform side that signs entries with the platform's signing key. Lower than 200 lines if a managed KMS is used.
- An optional feed endpoint backed by the platform's database event log. ~500 lines.

## 4. Minimal conformance set

For an OAN-conformant Web2 platform mirror:

- AgentCards at `/.well-known/tn/agent-card.json` (per-server endpoints) with platform-key signatures.
- RegistryManifest at `/.well-known/tn/registry-manifest.json`.
- A feed endpoint emitting `application/json-seq`.

## 5. Operational notes

A platform that signs entries with a single platform-wide key has a single point of failure for revocation. Platforms SHOULD use per-account or per-publisher keys where the user's identity is known and signed-by-publisher entries can be supported. Where the platform must sign on behalf of users, the platform's key MAY be used; this MUST be documented in the platform's `inclusion_criteria`.

## 6. References

- Smithery: <https://smithery.ai>.
- Glama: <https://glama.ai>.
- PulseMCP: <https://www.pulsemcp.com>.
- TNIP-001 OAN Resolver.
- TNIP-004 OAN Discover.
- TNIP-006 OAN Federation.
