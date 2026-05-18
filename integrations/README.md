# OAN Integration Playbooks

This directory contains per-ecosystem playbooks describing how an existing system can adopt OAN. Each playbook is informational, not normative — the OAN specs in `spec/` are the authority.

## Why playbooks

The OAN specs define wire formats and protocol semantics. They do not describe the operational path by which an existing registry, marketplace, blockchain, or platform adds OAN participation. The playbooks here close that gap.

A playbook answers, for one ecosystem:

- What OAN specs apply.
- Which existing data structures map onto which OAN wire types.
- What is mechanical translation versus what requires new code.
- The minimal conformance set for that ecosystem.

## Playbooks

| File | Ecosystem | Lead spec |
|---|---|---|
| `tenzro.md` | Tenzro Network (full-stack reference) | All six |
| `ethereum.md` | Ethereum mainnet contracts (ERC-8004, ENS) | TNIP-001, TNIP-005 |
| `mcp.md` | MCP Registry and MCP servers | TNIP-001, TNIP-006 |
| `a2a.md` | A2A protocol implementations | TNIP-001 |
| `agntcy.md` | AGNTCY Agent Directory | TNIP-001, TNIP-006 |
| `web2.md` | Web2 platforms (Smithery, Glama, PulseMCP, vendor directories) | TNIP-001, TNIP-006 |
| `payments.md` | Payment protocols (AP2, x402, MPP, ACP) — settlement legs | cross-cutting |

## Adding a playbook

A playbook for a new ecosystem follows the structure:

1. Status (informational).
2. Why this ecosystem.
3. Per-spec mapping (which OAN wire types map to existing structures).
4. Adoption path (mechanical translation vs. new code).
5. Minimal conformance set.
6. References.

Submit playbooks via pull request to the OAN repository.

## What playbooks are not

Playbooks are not normative for OAN specs. A claim in a playbook that conflicts with a spec is wrong; the spec is authoritative.

Playbooks are not endorsements. Listing an ecosystem here documents that adoption is feasible; it does not certify any specific deployment.

Playbooks are not roadmaps. They describe the mapping; the actual adoption work is the ecosystem's to schedule.

## References

- OAN Overview (`spec/00-overview.md`).
- TNIP-001 OAN Resolver (`spec/01-resolver.md`).
- TNIP-002 OAN Skills (`spec/02-skills.md`).
- TNIP-003 OAN Mesh (`spec/03-mesh.md`).
- TNIP-004 OAN Discover (`spec/04-discover.md`).
- TNIP-005 OAN Validation (`spec/05-validation.md`).
- TNIP-006 OAN Federation (`spec/06-federation.md`).
