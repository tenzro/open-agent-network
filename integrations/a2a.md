# OAN Integration: A2A (Agent-to-Agent) Protocol

**Status:** Informational.

## 1. Why A2A

The Google Agent-to-Agent (A2A) protocol is the canonical agent-mesh transport in 2026 alongside MCP. A2A defines:

- A `/.well-known/agent.json` Agent Card with skills.
- A JSON-RPC 2.0 dispatcher at `/a2a` for message and task operations.
- An SSE streaming endpoint at `/a2a/stream`.

A2A's Agent Card overlaps significantly with the OAN AgentCard. OAN's role is to add identity (DIDs), payments, validation refs, and federation — all of which A2A delegates to "out of scope" today.

## 2. Per-spec mapping

### 2.1 TNIP-001 (Resolver)

An A2A Agent Card projects to an OAN AgentCard:

| OAN AgentCard field | A2A Agent Card source |
|---|---|
| `id` | A2A `id` (when DID-shaped); else derive `did:web:<host>` from the host. |
| `version` | A2A `version`. |
| `verification_methods` | A2A `verificationMethods` if present; otherwise derive from the host's TLS cert (less ideal). |
| `transports[]` | A2A endpoints (`/a2a` and `/a2a/stream`) projected as the `a2a` transport entry. |
| `skills[]` | A2A `skills`. |
| `signature` | New — A2A does not require a detached signature on the Agent Card today. OAN publishers MUST add one. |

The A2A `/.well-known/agent.json` URI continues to serve A2A clients. OAN publishers SHOULD additionally serve the AgentCard at `/.well-known/tn/agent-card.json` for clients that resolve OAN-natively.

### 2.2 TNIP-002 (Skills)

A2A skills can be projected to OAN Skills. A2A skills are less structured than OAN skills (no required versioning, no required content hash). Projection requires augmenting the A2A skill record with:

- A semver version (default to `0.1.0` if not specified).
- An author DID.
- A content hash over the canonical skill record.
- A signature.

### 2.3 TNIP-005 (Validation)

A2A defines a notion of "tasks" with results. A ValidationRecord MAY reference an A2A task by its task ID and the Agent Card's DID. The `transport_refs` field of the OAN ValidationRecord carries the A2A task ID for traceability.

## 3. Adoption path

### 3.1 Mechanical translation (A2A server → OAN)

- A2A Agent Card → OAN AgentCard projector. ~250 lines.
- A2A server publishes both `/.well-known/agent.json` (A2A) and `/.well-known/tn/agent-card.json` (OAN). The OAN version adds the signature.
- A `/oan/sign` extension to the A2A SDK that signs the Agent Card per JCS.

### 3.2 New code

- An A2A server SDK extension producing OAN Skills format. ~400 lines.
- An A2A server SDK extension emitting OAN ValidationRecords for completed tasks. ~600 lines.

## 4. Minimal conformance set

For an OAN-conformant A2A server:

- AgentCard at `/.well-known/tn/agent-card.json` with a JCS signature.
- The AgentCard's `transports[]` includes the A2A transport with the correct endpoints.
- DID-shaped `id` field (A2A's `id` format MAY be looser).

## 5. References

- A2A Protocol (Google).
- TNIP-001 OAN Resolver.
- TNIP-002 OAN Skills.
- TNIP-005 OAN Validation.
