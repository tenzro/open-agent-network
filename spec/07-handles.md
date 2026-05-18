# TNIP-007: OAN Handles

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Handles specifies human-readable names for agents — the agent-web equivalent of domain names on the web. A handle is a string of the form `name@root` (e.g., `acme@dns`, `alice@chain.eth`, `bob@example.org`). Handles resolve to a DID, which then resolves to an AgentCard via TNIP-001. The spec defines three resolution roots — DNS-rooted, on-chain-rooted, and federation-rooted — each with normative resolution semantics. Handles are the address-bar primitive ("I know who I want, take me there"); Discover (TNIP-004) is the search-engine primitive ("describe what I need"). The two are complementary: a Discover result MAY carry a handle for memorable later access; a handle MAY route to a Discover query for fallback. The spec does not mandate a single canonical handle root; multiple roots coexist by design.

## 3. Motivation

Agents need human-memorable names. Today's agent web has DIDs (machine-readable, not memorable) and ad-hoc URLs. The web solved this with DNS, which gave businesses an address that was both memorable and dereferenceable. The agent web has no equivalent.

Three ecosystems already operate de-facto handle systems with incompatible roots:

- **DNS-rooted handles.** A2A AgentCards live at `/.well-known/agent-card.json` under a domain; that domain is a handle. Mature infrastructure: DNSSEC, ACME, CAA records.
- **On-chain handles.** ENS subdomains for agents (`agent.acme.eth`), Farcaster `@names`, Lens handles, ATProto `did:plc` aliases. Censorship-resistant, but split across chains.
- **Federation-rooted handles.** Mastodon `@user@instance.tld`, Matrix `@user:server`, ATProto `@user.bsky.social`. Pluralistic, but each ecosystem is a silo.

Handles provide three properties no DID alone provides:

1. **Memorability.** A user can type `acme` instead of `did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e`.
2. **Continuity.** A handle survives DID rotation: a DID can change behind the same handle, just as a web server's IP can change behind the same DNS name.
3. **Branding.** A business can publish one handle and route every customer interaction (commerce, knowledge, payments, infrastructure) through their agent gateway. The agent becomes the front door.

Without handles, each agent web ecosystem reinvents naming and ends up balkanized. With them, an agent has a single human-readable identity that any conformant client can resolve, regardless of which root the operator chose.

## 4. Specification

### 4.1 Handle syntax

A handle is a UTF-8 string of the form:

```
name @ root
```

where:

- `name` is a sequence of one or more labels separated by `.`. A label is a non-empty string of Unicode characters excluding `@`, whitespace, and the ASCII control range. Labels MUST be normalized to NFC and lowercased per Unicode CaseFolding (case-insensitive comparison). Labels MUST NOT exceed 63 octets after UTF-8 encoding (matches DNS label length).
- `@` is the literal U+0040 commercial-at separator.
- `root` is a non-empty token from the set `{dns, chain, <federation-root-id>}` (case-insensitive, lowercased on canonicalization). The token `chain` is followed by an optional CAIP-2 chain id and contract reference: `chain.eip155:1.0xabc...`. Federation roots are namespaced strings registered with a federation root operator (e.g., `bsky.social`, `example.org`).

A handle SHOULD NOT exceed 253 octets total (matches DNS name length). Implementations MUST reject handles exceeding 512 octets.

Examples:

| Handle | Root | Resolves via |
|---|---|---|
| `acme@dns` | DNS | A `_oan.acme.com` TXT or SVCB record. |
| `acme@chain.eip155:1` | On-chain (Ethereum mainnet) | An ENS or ERC-8004 lookup. |
| `agent.acme.eth@chain.eip155:1` | On-chain (ENS) | ENS `acme.eth` → text record. |
| `alice@example.org` | Federation (any operator) | Federation root operated by the named operator. |
| `bob@bsky.social` | Federation (any operator) | Federation root operator's lookup API. |

### 4.2 The resolution algorithm

To resolve a handle to a DID and then to an AgentCard, an implementation MUST:

1. Parse the handle into `(name, root)`. If the handle does not parse, return `INVALID_HANDLE`.
2. Apply NFC normalization and Unicode CaseFolding to `name`. Apply ASCII case-folding to `root`.
3. Dispatch to the root-specific resolver per §4.3, §4.4, or §4.5.
4. Receive a DID from the root-specific resolver.
5. Resolve the DID to an AgentCard per TNIP-001.
6. Verify that the AgentCard's `handles[]` array (per TNIP-001 schema) contains an entry matching `(name, root)`. If absent, the resolution MUST fail with `HANDLE_NOT_BOUND`. The AgentCard's handle list is advisory; the authoritative binding is the root-side record from step 4.

A client MAY skip step 6 (the back-pointer check on the AgentCard) for performance, but MUST log a warning. Skipping it weakens the binding from bidirectional to unidirectional; a stale AgentCard could be served by a DID after a handle has moved.

### 4.3 DNS-rooted resolution

A handle `name@dns` resolves via DNS. The root-specific resolver:

1. Treat `name` as a DNS-compatible domain. If `name` does not contain a `.`, append the handle-default zone `oan.org` (per the recommended public root described below). Else, treat `name` directly.
2. Query the SVCB record at `_oan.<name>` per RFC 9460. If present, the SVCB record's `agentcard-uri` SvcParamKey points to an `https://` URL of the AgentCard. Fetch and verify it.
3. If no SVCB record, query the TXT record at `_oan.<name>`. The TXT record SHOULD be of the form `v=oan1; did=<did>; agentcard=<https-url>`. The `did=` field is authoritative; the `agentcard=` field is a hint.
4. If neither SVCB nor TXT is present, return `HANDLE_NOT_FOUND`.

DNSSEC validation, where deployed, is REQUIRED to consider the result authoritative. A non-DNSSEC-validated result is acceptable but MUST be flagged to the caller as `unverified-dns`.

The handle-default zone `oan.org` is operated by the Tenzro Foundation editorial board. Sub-roots are RECOMMENDED; e.g., `acme.com` operates its own zone and publishes `_oan.acme.com` records. Operating a sub-root requires no permission from the Foundation.

### 4.4 On-chain-rooted resolution

A handle `name@chain.<caip-2>` resolves on a specific chain. The root-specific resolver:

1. Parse `<caip-2>` as a CAIP-2 chain identifier per RFC-CAIP-2 (e.g., `eip155:1` for Ethereum mainnet, `eip155:137` for Polygon).
2. Locate the chain's OAN Handle Registry contract. The contract address is published in `spec/registries/handle-registries.json` and updated by the editorial board as registries deploy. Implementations MAY pin contract addresses out-of-band.
3. Call `resolveHandle(bytes32 handleHash) returns (bytes did, address controller, bytes32 agentCardCid)` where `handleHash` is `keccak256(NFC(name))`. The contract returns the bound DID and an optional Mesh CID for the AgentCard.
4. If the call returns the zero DID, return `HANDLE_NOT_FOUND`.

For ENS-rooted handles (`<name>.eth@chain.eip155:1`), step 2 is replaced with the ENS resolver lookup per EIP-137, and the `did` is read from the `did` text record per EIP-634.

For ERC-8004-rooted handles (where the handle is a registered name in the ERC-8004 Identity Registry), step 2 dispatches to the ERC-8004 contract.

A canonical Solidity interface for OAN Handle Registry contracts is at `spec/wire/handle-registry.sol`.

### 4.5 Federation-rooted resolution

A handle `name@<federation-root-id>` resolves via a federation root operator. A federation root operator publishes a `HandleRootCard` at `https://<federation-root-id>/.well-known/tn/handle-root.json`:

| Field | MUST/MAY | Description |
|---|---|---|
| `root_id` | MUST | The federation root identifier (matches the `@<root>` portion of handles it serves). |
| `operator_did` | MUST | DID of the operator; resolves via TNIP-001. |
| `lookup_endpoint` | MUST | HTTPS endpoint for handle-to-DID lookups. |
| `bulk_endpoint` | MAY | HTTPS endpoint for bulk-snapshot pulls (for federation mirroring per TNIP-006). |
| `inclusion_criteria` | MUST | Documented rules for handle issuance. |
| `dispute_endpoint` | MAY | HTTPS endpoint for handle-conflict disputes. |
| `signature` | MUST | Detached signature over JCS-canonicalized card. |

The lookup endpoint accepts `GET /lookup?handle=<urlencoded>` and returns:

```json
{
  "handle": "alice@example.org",
  "did": "did:tn:c1f4a8d0-...",
  "issued_at": "2026-04-01T00:00:00Z",
  "agentcard_uri": "https://alice.example/.well-known/tn/agent-card.json",
  "signature": { "...": "..." }
}
```

A `404` response with `{"error": "handle-not-found"}` is the canonical "no such handle" response.

Any operator MAY run a federation root; the protocol is permissionless. The reference implementation (Tenzro Network) operates a federation root identifier published in its `implementations/tenzro.md` mapping.

### 4.6 Bidirectional binding

An AgentCard MAY publish bound handles in its `handles[]` array (already present in `spec/wire/agent-card.schema.json`):

```json
"handles": [
  {"handle": "acme@dns", "root": "dns", "primary": true},
  {"handle": "acme@chain.eip155:1", "root": "chain"}
]
```

An AgentCard's claimed handles are advisory hints to clients. Authoritative resolution is from a handle root *to* a DID, not from a DID *to* a handle. A handle root that does not have the back-binding to the DID is the source of truth; the AgentCard's claim is a convenience.

A client that resolves a handle MUST verify the back-pointer in the AgentCard's `handles[]`. A client that resolves a DID and reads its `handles[]` MUST resolve each claimed handle through its root and confirm the binding before treating it as authoritative.

### 4.7 Handle transfer

A handle's controller may transfer the handle to a different DID. Transfer semantics are root-specific:

- **DNS-rooted.** Update the `_oan.<name>` TXT or SVCB record. The previous AgentCard MUST publish a `handles[].migrated_to: did:...` entry signed by the previous DID for at least the TTL of the DNS record (RECOMMENDED: 30 days). Clients caching the old DID MUST honor the migration pointer.
- **On-chain.** Call `transferHandle(bytes32 handleHash, bytes newDid)` on the registry contract. The contract emits a `HandleTransferred` event. Clients MAY observe the event log for cache invalidation.
- **Federation-rooted.** Operator-specific. The operator MUST publish a transfer record signed by both old and new DID controllers; the lookup endpoint MUST serve the new DID after the transfer effective time.

The previous DID MUST honor `also_known_as` continuity (per TNIP-001 amendments) so that resolvers following old references can find the new DID.

### 4.8 Reserved handles

The following handle names are RESERVED across all roots and MUST NOT be issued by root operators:

- `localhost`, `local`, `internal`, `private` — RFC 6761 special-use rationale.
- `nobody`, `anonymous`, `null`, `undefined`, `void` — semantic clarity.
- `oan`, `tn`, `foundation` — protocol-namespace reservations (the editorial board MAY use these).

Root operators MAY reserve additional handles for their root.

### 4.9 Internationalization

Handles support Unicode. Resolvers MUST apply Unicode normalization NFC and CaseFolding before comparison.

Homograph attacks are a known risk. Root operators SHOULD apply IDNA 2008 + UTS #46 transitional rules (per RFC 5891 / RFC 5895) and SHOULD reject handles with mixed-script labels unless an explicit policy permits them.

For DNS-rooted handles, A-label encoding (Punycode) is the wire form per RFC 5891; clients MAY display the U-label form.

### 4.10 Vendor neutrality (normative)

A handle root MUST NOT carry an org name that structurally privileges that org's product within the protocol. A federation root token (e.g., `bsky.social`, `example.org`) identifies the operator, not the protocol. The protocol identifier remains OAN.

A handle resolution implementation MUST support at least DNS-rooted and one of the other two roots. An implementation that supports only one root is non-conformant.

A handle root operator MUST publish their `inclusion_criteria` in machine-readable form. Opaque issuance ("we issue handles however we want") is non-conformant.

A federation root operator MUST publish their `dispute_endpoint` (or document its absence as a deliberate posture). The protocol does not pick a dispute resolution mechanism; the operator does.

The protocol does not operate a canonical handle root. ENS-on-Ethereum is one root; `_oan.<domain>` for any domain is another; any federation root operator publishing a `HandleRootCard` per §4.5 is another. Multiple parallel roots coexist by design.

## 5. Wire format

Schemas at:
- `spec/wire/handle-root-card.schema.json` — federation root descriptor.
- `spec/wire/handle-resolution.schema.json` — lookup-response envelope.
- `spec/wire/handle-registry.sol` — Solidity interface for on-chain registries.

Existing `spec/wire/agent-card.schema.json` already carries the `handles[]` field for back-pointers (added in v0.1).

## 6. Security considerations

**Handle hijack via root compromise.** A compromised DNS zone, contract owner, or federation operator can re-bind a handle. Mitigation: clients MAY pin a `(handle, did)` mapping on first use (TOFU); the AgentCard `handles[].issued_at` field provides a first-seen anchor. Bidirectional binding (§4.6) requires both root and DID to be compromised to forge a handle silently.

**Homograph attacks.** A look-alike handle (e.g., Cyrillic "а" instead of Latin "a") deceives users. Mitigation: §4.9 (IDNA 2008 + UTS #46); clients SHOULD render handles with mixed-script warnings.

**Stale resolution.** A cached handle resolution outlives a transfer. Mitigation: §4.7 transfer-record TTLs; clients SHOULD respect TTLs from each root.

**Squatting.** Memorable handles are squatted. Mitigation: protocol-level mitigation is impossible without picking a winner; root operators MAY apply policy (auctions, first-come-first-served, trademark dispute). The protocol is silent.

**Cross-root confusion.** Two roots issue colliding `name` (`acme@dns` vs. `acme@chain.eip155:1`) bound to different DIDs. Mitigation: this is by design; handles include their root. UI implementations MUST display the full handle (`name@root`), not just `name`.

**Privacy of resolution.** A resolver-operator sees every handle a client looks up. Mitigation: for DNS-rooted, encrypted DNS (DoH/DoT/DoQ) reduces leak. For on-chain, RPC endpoint choice matters. For federation, OHTTP wrapping (per gap-analysis-2026-05 M5) MAY apply.

**Replay of transfer records.** An adversary replays an old transfer. Mitigation: transfer records carry timestamps and root-specific monotonic counters (block height, DNS serial, operator sequence number).

**Censorship at root.** A root operator refuses to resolve. Mitigation: operate or use multiple roots. The protocol guarantees plurality by not designating a canonical root.

**Free expression vs. abuse.** Root operators face content/abuse policy decisions. Mitigation: §4.10 requires `inclusion_criteria` to be public; users MAY choose roots whose policies they accept.

## 7. Implementation notes

A minimum-viable handle resolver is ~600 lines:

- A handle parser (Unicode-aware).
- A DNS resolver (use any system resolver with `_oan.<name>` query).
- A chain-RPC client for one chain (Ethereum mainnet via any RPC).
- An HTTPS client for federation-root lookup endpoints.
- An AgentCard fetcher per TNIP-001 for the back-pointer check.

A unified resolver across all three root types MAY be offered as a hosted service (`POST /api/handle/resolve`) by any implementation. The wire format is the protocol, not any single gateway.

For DNS-rooted handles, the `_oan` underscore label avoids collision with regular domain records. SVCB is preferred over TXT because it is structured, versioned, and supports priority/fallback.

For on-chain handles on Ethereum, ENS is the obvious bridge: `acme.eth` already resolves to a controller; adding a `did` text record per EIP-634 makes ENS handles instantly OAN-compatible. ERC-8004 Identity Registry is another natural target (Ethereum mainnet, 2026-01-29 [VERIFY]).

For federation-rooted handles, the lookup endpoint is small and CDN-cacheable. A federation root operator can run on a single small server; latency is bounded by HTTPS RTT.

The reference Tenzro implementation operates an on-chain handle registry as a precompile alongside `IdentityRegistry`. Other implementations (ENS-bridge, plain DNS, federation operators) are encouraged.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174.*
- IETF. *RFC 8785: JSON Canonicalization Scheme.*
- IETF. *RFC 9460: Service Binding and Parameter Specification via the DNS (SVCB and HTTPS RRs).*
- IETF. *RFC 1035: Domain Names — Implementation and Specification.*
- IETF. *RFC 5891: Internationalized Domain Names in Applications (IDNA): Protocol.*
- IETF. *RFC 5895: Mapping Characters for Internationalized Domain Names.*
- IETF. *RFC 6761: Special-Use Domain Names.*
- Unicode Consortium. *UTS #46: Unicode IDNA Compatibility Processing.*
- TNIP-001 OAN Resolver.

### 8.2 Informative

- Ethereum. *EIP-137: Ethereum Name Service.*
- Ethereum. *EIP-634: Storage of text records in ENS.*
- Ethereum. *ERC-8004: Trustless Agents.* Mainnet 2026-01-29 [VERIFY].
- AT Protocol. *Handles and DIDs.*
- Mastodon / W3C ActivityPub. *WebFinger handle resolution.*
- IETF. *RFC 7033: WebFinger.*
- Farcaster. *FNames specification.*
- Lens Protocol. *Handle specification.*
- Chain Agnostic Standards Alliance. *CAIP-2: Blockchain ID Specification.*
