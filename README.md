# Open Agent Network by Tenzro Foundation

> The standards layer for the agentic web. An open family of specifications for naming, discovery, skills, hosting, verification, and trust — stewarded by Tenzro Foundation so that anyone can build on it and no single party can lock it.

**Status:** Draft. Pre-publication. Specifications under active editing.
**Steward:** Tenzro Foundation (non-profit).
**Reference implementation:** [Tenzro Network](implementations/tenzro.md) — open-source, stewarded by the Foundation.
**License:** Apache-2.0.

---

## What this is

The Open Agent Network (TNIP-001..TNIP-022 to date) is a family of specifications for the *agentic web* — the layer of the Internet where autonomous AI agents discover, communicate with, transact with, and verify each other. Where the World Wide Web standardized hypertext (HTML), naming (DNS), and transport (HTTP) so anyone could publish a website, this family standardizes the equivalents for agents:

| Web (1990s) | Open Agent Network (2026) |
|---|---|
| DNS | **TNIP-001 Resolver** — DID → AgentCard resolution |
| HTML | **TNIP-002 Skills** — portable procedural-memory format |
| HTTP / TLS | **MCP / A2A** — message transport (already standardized; the standards layer above) |
| Web hosting | **TNIP-003 Mesh** — decentralized hosting + memory |
| Search engines | **TNIP-004 Discover** — conversational discovery across the agent web |
| Trust seals / CAs | **TNIP-005 Validation** — verifiable agent work via TEE/ZK/optimistic proofs |
| Web rings / directories | **TNIP-006 Federation** — cross-registry mirroring |
| Browser address bar | **TNIP-007 Handles** — human-readable agent names |
| Web hosting providers | **TNIP-008 Compute** — provider cards for inference and accelerator capacity |
| Bookmarks / cookies | **TNIP-009 Memory** — typed agent memory (episodic / semantic / procedural / scratchpad) |
| TLS client certs | **TNIP-010 Credentials** — selective-disclosure VCs |
| OAuth scopes | **TNIP-011 Auth** — UCAN-based delegated authority |

The standards do not replace [MCP](https://spec.modelcontextprotocol.io/) (Anthropic, donated to the Agentic AI Foundation) or [A2A](https://a2a-protocol.org/) (Google, donated to the Linux Foundation). They complement them. MCP is *transport between an agent and tools*; A2A is *transport between agents*; the Open Agent Network is the *web around them* — naming, discovery, skills, hosting, search, trust.

## Specifications

The family is three tiers: substrate (TNIP-001..006), composition (TNIP-007..011), and identity (TNIP-012..022). All specifications are sequenced under the unified TNIP-NNN numbering family.

**Substrate**

| ID | Title | Status |
|---|---|---|
| [TNIP-001](spec/01-resolver.md) | Resolver — Agent-DNS, DID resolution | Draft |
| [TNIP-002](spec/02-skills.md) | Skills — portable procedural-memory format | Draft |
| [TNIP-003](spec/03-mesh.md) | Mesh — decentralized hosting | Draft |
| [TNIP-004](spec/04-discover.md) | Discover — conversational discovery | Draft |
| [TNIP-005](spec/05-validation.md) | Validation — verifiable agent work | Draft |
| [TNIP-006](spec/06-federation.md) | Federation — cross-registry mirror | Draft |

**Composition**

| ID | Title | Status |
|---|---|---|
| [TNIP-007](spec/07-handles.md) | Handles — human-readable agent names (the address-bar primitive) | Draft |
| [TNIP-008](spec/08-compute.md) | Compute — provider cards for inference and accelerator capacity | Draft |
| [TNIP-009](spec/09-memory.md) | Memory — episodic / semantic / procedural / scratchpad memory | Draft |
| [TNIP-010](spec/10-credentials.md) | Credentials — selective-disclosure profile (VCDM 2.0, SD-JWT VC, BBS+) | Draft |
| [TNIP-011](spec/11-auth.md) | Auth — delegated authority (UCAN 1.0 profile) | Draft |

**Identity**

| ID | Title | Status |
|---|---|---|
| [TNIP-012](spec/12-identity.md) | Identity — guardian/agent hierarchy, KYC tiers, MPC custody | Draft |
| [TNIP-013](spec/13-delegation.md) | Delegation — spending policies, HITL approval, lifecycle controls | Draft |
| [TNIP-014](spec/14-knowledge.md) | Knowledge — knowledge graph and social intelligence layer | Draft |
| [TNIP-015](spec/15-marketplace.md) | Marketplace — intelligence marketplace protocol | Draft |
| [TNIP-016](spec/16-consensus.md) | Consensus — agent coordination and multi-agent consensus | Draft |
| [TNIP-017](spec/17-tenzro-binding.md) | Tenzro Binding — Tenzro Network identity + verification layer | Draft |
| [TNIP-018](spec/18-tempo-binding.md) | Tempo Binding — Tempo Network payment layer (TIP-20 USDC, MPP) | Draft |
| [TNIP-019](spec/19-canton-binding.md) | Canton Binding — Canton Network private settlement (DAML) | Draft |
| [TNIP-020](spec/20-evm-binding.md) | EVM Binding — ERC-8004 NFT identity registry on EVM chains | Draft |
| [TNIP-021](spec/21-solana-binding.md) | Solana Binding — R8004 Token-2022 soulbound identity on Solana | Draft |
| [TNIP-022](spec/22-x402-binding.md) | x402 Binding — x402 micropayment protocol binding | Draft |

The foundational paper is at [`papers/open-agent-network.md`](papers/open-agent-network.md). The May 2026 gap analysis vs. competing standards is at [`spec/gap-analysis-2026-05.md`](spec/gap-analysis-2026-05.md).

## Implementations

The standards are designed to be implementable on any substrate. Tenzro Foundation stewards both the specifications and the canonical reference implementation; other implementations are first-class peers and are encouraged.

- [**Tenzro Network**](implementations/tenzro.md) — the Foundation's reference implementation. Native L1 with TNZO settlement, ERC-8004 mirror, MCP/A2A servers, TEE/ZK validation, multi-modal inference. Covers the full TNIP-001..022 family — substrate, composition, and identity tiers — and is the benchmark against which conformance is measured. Open-source under Apache-2.0.
- [**Ethereum + ERC-8004**](implementations/ethereum.md) — partial implementation via the [ERC-8004 Trustless Agents](https://eips.ethereum.org/EIPS/eip-8004) standard (live on Ethereum mainnet 2026-01-29). Covers Identity / Reputation / Validation registries.

Independent implementations from other parties are welcome and listed under `implementations/` on filing. To add a new implementation, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Integration guides

- [Tenzro](integrations/tenzro.md) — how to expose your agent on Tenzro Network
- [Ethereum / ERC-8004](integrations/ethereum.md) — register an agent on Ethereum mainnet
- [Anthropic MCP](integrations/mcp.md) — make any MCP server discoverable
- [Google A2A](integrations/a2a.md) — make any A2A agent discoverable
- [Cisco AGNTCY](integrations/agntcy.md) — federate the AGNTCY Agent Directory
- [Web2 sites (NLWeb)](integrations/web2.md) — turn an existing website into a conformant agent
- [Payment rails (AP2 / x402 / MPP / ACP)](integrations/payments.md) — settle agent transactions

The full integration matrix is at [`integrations/README.md`](integrations/README.md).

## Why OAN exists

The web standardized hypertext for humans, but every layer below — payments, identity, accountability, safety, enforcement of policy, unit of settlement — was either retrofit (cards, OAuth, TLS, CAs) or never wire-level at all. The agentic web has the same shape but a tighter deadline: agents act autonomously, at machine speed, across organizational boundaries. The Open Agent Network exists because that shape demands six properties be present at the wire, not bolted on:

- **Payments at the wire.** HTTP/1.0 did not define payment because card networks assumed human-in-the-loop authorization. Agents do not have that loop by default. OAN puts payment endpoints on the AgentCard alongside data endpoints, so cost and settlement ride in the same envelope as the action they're paying for (TNIP-001, TNIP-022, TNIP-011).
- **Not another centralized AI or compute network.** A single-vendor inference API and a single hyperscaler compute network are convenient but reversible only via vendor migration. OAN federates discovery (TNIP-004, TNIP-006), publishes compute capacity from any provider (TNIP-008), and settles in an open unit (TNZO) so that no implementation, including the Foundation's reference, can lock the agentic web.
- **Accountability and transparency by construction.** Every action carries a signed identity (TNIP-001); every autonomous agent traces back to a guardian (TNIP-012); consequential operations leave a verifiable on-chain trace (TNIP-005, TNIP-013, TNIP-017..022); revocation cascades (TNIP-012, TNIP-013). The audit trail is not a feature you add — it is the wire format.
- **AI safety as protocol property.** The OWASP Agentic Top 10 and LLM Top 10 (excessive agency, goal manipulation, identity spoofing, memory tampering, sensitive disclosure) become enforcement surfaces in TNIP-013 (delegation scopes), TNIP-011 (UCAN attenuation), TNIP-005 (verifiable validation), TNIP-009 (signed memory provenance), and TNIP-010 (selective disclosure). Safety is enforced at the signing step, not asserted in policy.
- **Enforceability vs policy-as-PDF.** NIST AI RMF, the EU AI Act, ISO 42001 describe what *should* be true. OAN makes those properties unforgeable: a spending cap is enforced at the ERC-7579 validator when the user-operation is signed (TNIP-013); a UCAN chain is walked by the verifier before honoring delegated authority (TNIP-011); a relying party demanding a ValidationRecord refuses unsigned work (TNIP-005); a revoked credential is unusable everywhere within one federation hop (TNIP-012, TNIP-006). Same shift TLS made: from "policy says don't sniff" to "wire format makes sniffing useless."
- **TNZO as the unified settlement unit; AP2/x402/MPP/ACP as interop layers.** Gas, inference, TEE service, storage, skills, tasks, staking, and governance all settle in TNZO on the reference implementation — one unit, one ledger, no fragmentation. AP2 (Google mandates), x402 (Coinbase HTTP-402), MPP (Stripe/Tempo), and ACP (Anthropic) are first-class interop wrappers with TNIP-013 spending-policy enforcement at cart confirmation, session rotation, and per-transaction cap, so a human-in-the-loop escalation is a protocol property of the secondary payment leg rather than a UI convention.

## Why this family of standards exists

The agentic web is bigger than any single chain or vendor. Tenzro Foundation stewards this family of standards so that:

- Implementations can compete on quality without forking a brand.
- Standards bodies (IETF, W3C, Linux Foundation) can adopt or extend them through normal track processes.
- Other ecosystems (Ethereum, Solana, Sui, Web2) can implement profiles without joining anyone else's network.
- The standards survive any one implementation, including the Foundation's own reference.

This follows the same path as HTTP (CERN → IETF), MCP (Anthropic → Agentic AI Foundation), A2A (Google → Linux Foundation): a tightly-coupled standard + reference, with normative work that any third party can pick up and implement.

## Contributors

The standards family is open to contributors. Per-contributor credit is maintained in [CONTRIBUTORS.md](CONTRIBUTORS.md); historical context for the substrate, composition, identity, and governance lines that fed into the unified TNIP-NNN numbering is in [HISTORY.md](HISTORY.md).

## Governance

See [GOVERNANCE.md](GOVERNANCE.md). Stewarded by Tenzro Foundation with editor invitations open to implementers as adoption grows. No tokens. No airdrops. Apache-2.0.

## IETF / W3C track

Internet-Drafts are authored alongside the specs and intended for Independent Submission as a starting point, with the appropriate working groups identified for adoption:

- [`ietf/draft-tenzro-network-resolver-00.md`](ietf/draft-tenzro-network-resolver-00.md) — DID-to-AgentCard resolution; target WG: DNSOP.
- [`ietf/draft-tenzro-network-mesh-00.md`](ietf/draft-tenzro-network-mesh-00.md) — content-addressed agent-data hosting; target WG: under discussion (candidates: DPRIVE, HTTPbis, or a new BoF).
- [`ietf/draft-tenzro-network-handles-00.md`](ietf/draft-tenzro-network-handles-00.md) — human-readable agent handles via SVCB; target WG: DNSOP.
- [`ietf/draft-tenzro-network-compute-00.md`](ietf/draft-tenzro-network-compute-00.md) — provider cards for inference; target: Independent Submission pending IETF interest.

W3C track for TNIP-010 (Credentials) and TNIP-011 (Auth) targets the W3C Verifiable Credentials WG and the W3C CCG (UCAN / ZCAP-LD), respectively. A formal W3C Community Group for the family as a whole is anticipated once specs advance past Draft.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

---

*"The web didn't ask permission. Neither will the agentic web."*
