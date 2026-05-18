# OAN Integration: MCP Registry and MCP Servers

**Status:** Informational.

## 1. Why MCP

The Model Context Protocol (MCP) Registry hosted at `registry.modelcontextprotocol.io` is the most active MCP server directory in 2026. MCP servers themselves expose tool catalogs, prompts, and resource manifests. Both layers compose with OAN:

- The MCP Registry is a directory whose entries (servers) are agent-shaped and benefit from OAN-conformant publishing.
- MCP servers exposing the `tools/list` interface map naturally onto the OAN Skills format.

OAN does not replace MCP. MCP remains the transport. OAN provides identity, discovery, validation, and federation around MCP.

## 2. Per-spec mapping

### 2.1 TNIP-001 (Resolver)

An MCP server publishes a server card at `/.well-known/mcp/server.json` (the MCP convention). An OAN-conformant MCP server additionally publishes an AgentCard at `/.well-known/tn/agent-card.json`. The relationship:

| OAN AgentCard field | MCP source |
|---|---|
| `id` | A DID derived for this server (typically `did:web:<host>`). |
| `transports[]` includes `mcp` | MCP HTTP endpoint declared. |
| `skills[]` | Each MCP `tool` becomes a skill summary (skill manifest in OAN format optional but RECOMMENDED). |
| `payments[]` | If the MCP server charges, the payment endpoint. |
| `validation_refs[]` | Recent ValidationRecords (often empty for new MCP servers; populated as agents accumulate validation history). |

### 2.2 TNIP-002 (Skills)

MCP tools MAY be projected to OAN Skills. The mapping:

| OAN SKILL.toml field | MCP `tools/list` source |
|---|---|
| `skill.name` | tool `name` |
| `skill.description` | tool `description` |
| `skill.runtime.transports` | `["mcp"]` |
| `skill.inputs.schema` | tool `inputSchema` (JSON Schema, already MCP-native) |
| `skill.outputs.schema` | tool `outputSchema` if present |

The `skill.body.hash` field has no direct MCP equivalent — MCP tools are not content-addressed. An OAN-conformant projection MAY use a hash over the canonicalized tool definition as the body hash.

### 2.3 TNIP-006 (Federation)

The MCP Registry is an obvious federation target:

- The MCP Registry currently provides a REST API listing servers. An OAN federation wrapper translates this to a RegistryManifest with `feed_endpoint` emitting `json-seq` events for inserts/updates.
- Each server entry in the MCP Registry becomes an `agent_card` FeedEntry.
- The `entry_signature` is the MCP server operator's signature on the server card (where present).

## 3. Adoption path

### 3.1 Mechanical translation (MCP server → OAN)

- MCP server card → AgentCard projector. ~300 lines per server.
- MCP `tools/list` → OAN Skills export endpoint. ~400 lines.
- Implementations: MCP server SDKs in TypeScript (anthropic/typescript-sdk) and Python (mcp Python SDK) MAY add an `oan` extension exporting these.

### 3.2 New code (MCP Registry → OAN Federation)

- Translate MCP Registry's existing REST API into OAN Federation feeds. ~1,500 lines per TNIP-006 §7.
- The MCP Registry's server entries already carry signatures from the publishing operator; these are preserved byte-for-byte across the federation translation.

## 4. Minimal conformance set

For an OAN-conformant MCP server:

- AgentCard at `/.well-known/tn/agent-card.json`.
- AgentCard's `transports[]` includes the MCP transport with the correct endpoint.
- AgentCard's `skills[]` (or a separately-published skill manifest list) reflects the server's tool catalog.

For an OAN-conformant MCP Registry mirror:

- RegistryManifest at `/.well-known/tn/registry-manifest.json`.
- A feed endpoint emitting `application/json-seq` with FeedEntries for each server in the registry.
- `inclusion_criteria` documenting that the index includes MCP servers from the Registry.

## 5. References

- Model Context Protocol Specification.
- MCP Registry: <https://registry.modelcontextprotocol.io>.
- TNIP-001 OAN Resolver.
- TNIP-002 OAN Skills.
- TNIP-006 OAN Federation.
