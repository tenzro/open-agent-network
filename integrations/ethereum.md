# OAN Integration: Ethereum

**Status:** Informational.

## 1. Why Ethereum

Ethereum mainnet hosts two ecosystems already adjacent to OAN:

- **ERC-8004 (Trustless Agents).** Live on mainnet 2026-01-29. Provides on-chain agent identity, reputation, and validation registries.
- **ENS (Ethereum Name Service).** Provides DNS-style names that resolve to Ethereum addresses; ENS subdomains for agents are an emerging convention.

Neither is OAN-shaped today. Both are convertible.

## 2. Per-spec mapping

### 2.1 TNIP-001 (Resolver)

ERC-8004's IdentityRegistry contract maps to OAN agent identity. The mapping:

| ERC-8004 field | OAN AgentCard field | Notes |
|---|---|---|
| `agentId` (uint256) | `id` projected as `did:ethr:<address>` | `agentId = keccak256(utf8(did_string))` is the on-chain canonical form. |
| `agentDomain` (string) | AgentCard `transports[].endpoint` | Resolved to HTTPS endpoints. |
| `agentAddress` (address) | First entry in `verification_methods` (Secp256k1) | Ethereum address derived from the public key. |
| Reputation entries | `validation_refs` (filtered) | ERC-8004 ReputationRegistry feedback maps to OAN ValidationRecord summaries. |

ENS subdomains (`alice.agents.eth`) MAY be referenced as `did:ens:alice.agents.eth` (a non-W3C-registered method) or treated as DNS-style aliases that resolve via the ENS resolver to the underlying `did:ethr:` form.

### 2.2 TNIP-005 (Validation)

ERC-8004's ValidationRegistry is byte-compatible with OAN ValidationRecords:

- ERC-8004 `requestValidation(agentId, dataHash)` corresponds to creating an OAN ValidationRecord with `agent_did = did:ethr:<address>`, `work_hash = dataHash`.
- ERC-8004 `submitValidation(agentId, dataHash, response, score)` corresponds to the validator's attestation in the OAN ValidationRecord's `evidence` field (mode-dependent).
- ERC-8004 storage on-chain is one valid storage location per TNIP-005 §4.8.

A Tenzro-side or other off-chain ValidationRecord referencing an ERC-8004 entry by transaction hash and contract address satisfies TNIP-005's conformance.

### 2.3 TNIP-006 (Federation)

An Ethereum-anchored OAN federation participant:

- Indexes ERC-8004 IdentityRegistry events as `agent_card` FeedEntries.
- Indexes ERC-8004 ValidationRegistry events as `validation_record` FeedEntries.
- Publishes its RegistryManifest with `corpus_root` computed as a Merkle root over the indexed entries.
- The `entry_signature` for ERC-8004-derived entries is the original Ethereum transaction signature (Secp256k1 over the RLP-encoded transaction).

## 3. Adoption path

### 3.1 Mechanical translation

- ERC-8004 → OAN AgentCard projector. Reads on-chain registry, emits JSON. Estimated 500–800 lines.
- ERC-8004 → OAN ValidationRecord projector. Same. Estimated 300–500 lines.
- ENS subdomain → OAN AgentCard alias resolver. Estimated 200 lines.

### 3.2 New code

- An OAN federation participant indexing Ethereum mainnet events. Estimated 1,500–2,000 lines (event indexer + RegistryManifest publisher + feed endpoint).
- A Merkle-tree cache over the ERC-8004 corpus for `verifiability=merkle` discover queries. Estimated 500 lines.

## 4. Minimal conformance set

For an Ethereum-anchored OAN participant:

- ERC-8004 AgentCards projected at `https://<host>/.well-known/tn/agent-card.json` for any DID anchored to `did:ethr:<address>`.
- A RegistryManifest at `https://<host>/.well-known/tn/registry-manifest.json` describing the indexed Ethereum corpus.
- A feed endpoint emitting `application/json-seq` per RFC 7464.

## 5. References

- ERC-8004: Trustless Agents. Ethereum mainnet 2026-01-29.
- ENS: Ethereum Name Service.
- TNIP-001 OAN Resolver.
- TNIP-005 OAN Validation.
- TNIP-006 OAN Federation.
