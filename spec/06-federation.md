# TNIP-006: OAN Federation

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Federation specifies a pull-and-push mirroring protocol between agent registries. A registry publishes a `RegistryManifest` advertising its corpus root, its append-only update feed (signed log of inserts/updates/removes), and its mirror policy. A federation pull subscribes to another registry's update feed and applies entries that match local inclusion criteria. A federation push offers entries to another registry, which accepts or rejects per its policy. The result is that a query against any conformant Discover index sees a substantial federated view of the agent web.

## 3. Motivation

The agent web has many partial registries: MCP Registry, AGNTCY Agent Directory, Smithery, Glama, PulseMCP, ENS subdomains for agents, ERC-8004 identity contracts, OAN Discover indices, Tenzro's native registry. Without a federation protocol, each registry sees a partial slice. Bilateral scraping is fragile, lossy, and centralizes power around whoever scrapes hardest.

Federation has been a solved problem for email (SMTP), Usenet (NNTP), Mastodon (ActivityPub), DNS (zone transfers + recursive resolution). The agent web needs the same primitive, adapted to signed agent records.

## 4. Specification

### 4.1 The RegistryManifest

A registry publishes:

| Field | Required | Description |
|---|---|---|
| `registry_did` | MUST | Registry operator DID. |
| `version` | MUST | Manifest version. |
| `corpus_root` | MUST | Current Merkle root over the corpus. |
| `corpus_size` | MUST | Number of entries. |
| `feed_endpoint` | MUST | HTTPS endpoint for the append-only update feed. |
| `feed_format` | MUST | One of `json-seq` (RFC 7464), `protobuf-stream`, `ndjson`. |
| `pull_endpoint` | MUST | HTTPS endpoint for pulling specific entries. |
| `push_endpoint` | MAY | HTTPS endpoint for accepting pushes (omitted means pull-only). |
| `inclusion_criteria` | MUST | Documented inclusion rules. |
| `mirror_policy` | MUST | Documented rules for what is accepted on push. |
| `entry_kinds` | MUST | List of kinds the registry indexes (e.g., `agent_card`, `skill_manifest`, `mesh_node_card`, `validation_record`). |
| `signature` | MUST | Detached signature. |

The schema is at `spec/wire/registry-manifest.schema.json`.

### 4.2 Entry kinds

A registry MAY index any of:

- AgentCards (per TNIP-001).
- Skill manifests (per TNIP-002).
- MeshNodeCards (per TNIP-003).
- IndexCards from Discover (per TNIP-004).
- ValidationRecords (per TNIP-005).
- RegistryManifests of other federated registries (the federation graph).

The `entry_kinds` field declares what this registry indexes.

### 4.3 The update feed

The update feed is an append-only log of `FeedEntry` objects:

| Field | Required | Description |
|---|---|---|
| `seq` | MUST | Monotonically increasing sequence number. |
| `op` | MUST | One of `insert`, `update`, `remove`. |
| `entry_kind` | MUST | One of the registry's `entry_kinds`. |
| `entry_id` | MUST | Canonical identifier of the entry (DID for AgentCards, NIA-tuple for skills, etc.). |
| `entry_version` | MUST iff `op` ∈ `{insert, update}` | Version of the entry. |
| `entry_hash` | MUST iff `op` ∈ `{insert, update}` | Content hash of the entry. |
| `entry_signature` | MUST iff `op` ∈ `{insert, update}` | Original publisher signature on the entry. Preserved across federation. |
| `revocation_evidence` | MUST iff `op = remove` | Signed evidence of revocation by the original publisher. |
| `published_at` | MUST | ISO 8601 UTC. |
| `feed_signature` | MUST | Registry's signature over the FeedEntry. |

The feed MUST preserve `entry_signature` byte-for-byte across federation. A registry that re-signs an entry is non-conformant; it MAY add `feed_signature` (the registry's signature on the FeedEntry envelope), but MUST NOT alter the original publisher's signature on the entry itself.

### 4.4 Pull federation

A subscriber polls or streams from a publisher's `feed_endpoint`. The wire format is one of `json-seq`, `protobuf-stream`, or `ndjson`. Subscribers:

- MUST track the highest `seq` they have applied.
- MUST resume from `seq+1` on reconnect.
- MUST verify `feed_signature` on each entry.
- MUST verify `entry_signature` on each entry's payload.
- MUST apply local `inclusion_criteria` filtering after verification (filtering before verification opens censorship).
- MUST honor `op=remove` and remove the entry from local index.
- MAY apply local indexing (re-index for embeddings, etc.) but MUST NOT alter the original entry payload.

### 4.5 Push federation

A registry that advertises a `push_endpoint` accepts pushes from other registries. The push protocol:

- The pushing registry POSTs a `FeedEntry` to the receiving registry's `push_endpoint`.
- The receiving registry verifies signatures.
- The receiving registry applies its `mirror_policy` (license filtering, reputation thresholds, geographic filtering, content-policy filtering).
- The receiving registry returns one of: `accepted` (entry inserted/updated locally), `rejected` (with documented reason code), `deferred` (under review).

Pushes are advisory; `mirror_policy` is the receiving registry's product. A receiving registry that rejects all pushes is conformant (pull-only is a valid posture).

### 4.6 Revocation and subject-redaction propagation

OAN distinguishes three removal verbs, each with a different propagation rule:

1. **Publisher revocation** — the original publisher signs a `revocation_evidence` with `initiator=publisher`. Registries observing the revocation MUST propagate via `op=remove`. Subscribers honoring revocation MUST remove from local index.

2. **Subject redaction** — a party who is the *subject* (not publisher) of a record exercises a deletion right (TNIP-003 §4.6, TNIP-009 §4.9). The signed evidence carries `initiator=subject` plus a Verifiable Credential of standing (per TNIP-010). Registries MUST propagate via `op=remove` even though the publisher did not sign the request. Receiving registries MUST evaluate the standing assertion against their `mirror_policy` and applicable law; on accepting, the registry removes the entry and retains the redaction receipt for auditability.

3. **Regulator takedown** — a regulator-DID signs a takedown with `initiator=regulator`. Receiving registries SHOULD respect takedowns issued by regulators they recognize (per `mirror_policy.recognized_regulators`); registries MAY decline takedowns from unrecognized issuers and MUST publish their decision with a reason code.

A registry MUST NOT silently retain an entry against a valid removal of any verb. A registry MAY archive (for auditability) but MUST NOT serve a removed entry as a current result. A registry that rejects a removal MUST publish a signed `RemovalDenied` response with a reason code.

This addresses `gap-analysis-2026-05` M3.

### 4.6a Mirror policy

A registry's `mirror_policy` (declared in its RegistryManifest) MAY include:

| Field | Description |
|---|---|
| `blocklist_uri` | URI of a signed list of entry-ids the registry refuses to mirror. |
| `licenses_accepted` | Allowlist of SPDX licenses for mirrored entries. |
| `regions_accepted` | Geographic policies (e.g., regulatory regions). |
| `recognized_regulators` | DIDs of regulators whose takedowns the registry honors. |
| `min_validation_records` | Minimum TNIP-005 records required for mirroring an agent. |

The mirror policy MUST be machine-readable; `mirror_policy_document` is one of the recognized `entry_kinds` so policies are themselves discoverable and signed.

This addresses `gap-analysis-2026-05` M10.

### 4.7 Conflict resolution

When two registries disagree on the latest version of an entry, the entry's `entry_version` is the tiebreaker. Higher `entry_version` wins. If versions are equal, the publisher's most recent signed timestamp wins. If signatures are corrupted on either side, the entry MUST be re-fetched from the publisher's authoritative source per TNIP-001.

### 4.8 Vendor neutrality (normative)

A federation participant MUST be implementable atop an existing registry storage layer. A team that operates an MCP Registry, AGNTCY directory, or Smithery clone MUST be able to add OAN Federation by implementing the manifest, the feed, and the pull/push endpoints — not by rewriting their backend.

A federation graph MUST NOT have a central operator. The protocol is peer-to-peer; topology is per-operator policy.

## 5. Wire format

Schemas at:
- `spec/wire/registry-manifest.schema.json`
- `spec/wire/feed-entry.schema.json`

Recommended on-the-wire encoding for the feed: `json-seq` per RFC 7464 (newline-delimited or record-separator-delimited).

## 6. Security considerations

**Forged entries.** An adversary registry pushes forged entries to a victim. Mitigation: every entry carries the original publisher's signature; receiving registries MUST verify before accepting.

**Replay.** An adversary replays an old FeedEntry. Mitigation: `seq` is monotonically increasing per registry; a receiver tracks the highest applied seq and rejects equal-or-lower.

**Censorship via mirror policy.** A registry filters aggressively. Mitigation: federation is many-to-many; multiple parallel registries provide alternate views. Discover (TNIP-004) `verifiability=merkle` lets clients detect silent censorship in a specific index.

**Revocation lag.** A revoked entry persists in mirror registries past the publisher's revocation. Mitigation: revocation propagates through feeds; subscribers that lag SHOULD periodically re-sync from the authoritative source per TNIP-001.

**Loop amplification.** Two registries that pull from each other amplify entries on every cycle. Mitigation: subscribers track entries by `(entry_kind, entry_id, entry_version)`; an entry already at the current version is a no-op.

**Sybil registries.** An adversary stands up many registries to manipulate federated views. Mitigation: registries have DIDs and reputation; clients combining federated results MAY weight by per-registry reputation. The protocol does not enforce a reputation system; clients build one.

## 7. Implementation notes

A reference federation participant can be a 1,500-line service:

- HTTP server exposing `feed_endpoint`, `pull_endpoint`, optionally `push_endpoint`.
- A storage backend (any database supporting append-only logs).
- A signature verification path (Ed25519 + extensible).
- A subscriber loop polling N upstream feeds.

The MCP Registry (registry.modelcontextprotocol.io v0.1) is an obvious federation target. AGNTCY Agent Directory is another. A reference implementation may translate MCP Registry's existing API into OAN Federation feeds — the entries already carry signatures; the wrapper is thin.

The choice of `json-seq` for the feed is per RFC 7464, designed for streaming JSON records over HTTP. Protobuf streams are also acceptable for high-throughput cases.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174.*
- IETF. *RFC 7464: JavaScript Object Notation (JSON) Text Sequences.* 2015.
- IETF. *RFC 8785: JSON Canonicalization Scheme.*
- TNIP-001 OAN Resolver.
- TNIP-002 OAN Skills.
- TNIP-003 OAN Mesh.
- TNIP-004 OAN Discover.
- TNIP-005 OAN Validation.

### 8.2 Informative

- IETF. *RFC 5321: Simple Mail Transfer Protocol.*
- IETF. *RFC 3977: Network News Transfer Protocol (NNTP).*
- W3C. *ActivityPub.* (Mastodon federation.)
- IETF. *RFC 1035: Domain Names — Implementation and Specification.* (DNS federation.)
- Linux Foundation. *Model Context Protocol Registry.*
- Cisco AGNTCY. *Agent Directory.*
