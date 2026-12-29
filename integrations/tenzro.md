# OAN Integration: Tenzro Network

**Status:** Informational.

## 1. Pointer

The detailed Tenzro mapping lives at `implementations/tenzro.md`. This file is a short integration-oriented summary; the full per-spec mapping and its conformance gaps are in the implementation document.

## 2. What Tenzro provides

Tenzro Network is one implementation of OAN; nothing in the OAN specs privileges it. Against TNIP-001 through TNIP-006 it provides:

- **Identity (TNIP-001):** TDIP `did:tenzro:` identities with W3C DID Documents resolved from consensus state. Keys are ML-DSA-65, with an SLH-DSA-SHAKE-192s second key for identity roots; a human's key is derived from a passkey, a machine's is rooted in its TPM 2.0 or Secure Enclave. A delegated agent's authority is its consensus Terms. The node serves a signed A2A Agent Card and a DID Document, not yet an OAN AgentCard.
- **Skills (TNIP-002):** no skill format in the protocol. OpenClaw skills use `SKILL.md`; applications run in harnesses over the public RPC/MCP/A2A surface, and a generic registry in consensus state carries entries anchored to the harness module that interprets them.
- **Mesh (TNIP-003):** erasure-coded storage over the iroh data plane with Merkle chunk-sampling possession proofs checked by validators, paid through storage compute claims. No MeshNodeCard or OAN receipts yet.
- **Discover (TNIP-004):** model, provider and registry listings only; no Discover index.
- **Validation (TNIP-005):** TEE attestation verification (Intel TDX, AMD SEV-SNP, AWS Nitro, NVIDIA as a composite), ZK attestations recorded in consensus state and read through the `ZK_VERIFY` precompile (statements accepted only when they verify in all three of Tenzro's proof systems), signed inference receipts, and native optimistic verification of inference through `InferenceFault`. No ValidationRecord envelope and no restaked mode.
- **Federation (TNIP-006):** none.

For the later TNIPs, Tenzro's settlement asset is TNZO on the Tenzro ledger (CAIP-2 `tenzro:<chain_id>`), and its payment surfaces include x402 (wire version 2, with the node's own facilitator), MPP, AP2 mandates (which only narrow an agent's Terms), ACP, UCP and escrow vouchers. The ledger runs EVM execution, with the canonical ERC-8004 registries predeployed at genesis, and serves an SVM token view. This document does not claim conformance to TNIP-007 through TNIP-022; Tenzro has no Canton or Tempo settlement integration.

## 3. Adoption path

The steps that would bring Tenzro to OAN conformance, in order:

- **Read-only publication:** emit an AgentCard, MeshNodeCard and ValidationRecord envelopes at OAN-conformant locations, projected from Tenzro's existing records without changing its internal data model.
- **Federation push:** publish a RegistryManifest and a feed endpoint per TNIP-006, so other registries can pull from Tenzro.
- **Federation pull:** subscribe to other registries' feeds and mirror their entries.

None of these steps is implemented today.

## 4. Minimal conformance set

For a Tenzro deployment to claim OAN conformance, the following must be true; none is today:

- AgentCards published at `/.well-known/tn/agent-card.json` per TNIP-001 §4.6, signed under JCS (RFC 8785). Tenzro's A2A Agent Card is already JCS-canonicalized and signed with the machine's ML-DSA-65 key, but follows the A2A schema and describes the node.
- MeshNodeCard published per TNIP-003 §4.1.
- ValidationRecords emitted as OAN-shaped JSON envelopes per TNIP-005 §4.2 from Tenzro's ZK attestations, TEE verification results and inference receipts.

## 5. References

- `implementations/tenzro.md` — full mapping.
- Tenzro Network repo: <https://github.com/tenzro/tenzro-network>.
- TNIP-001 through TNIP-022 in `spec/`.
