# TNIP-003: OAN Mesh

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Mesh specifies a content-addressed, attested, paid hosting primitive for agent data. A Mesh node accepts a blob and an `AttestationRequest` (signed claim from the publisher: blob is associated with a specific DID, has a retention horizon, is paid via a specific payment proof) and returns a `MeshReceipt` (signed binding of content hash, storage commitment, proof scheme, and node signature). Mesh receipts are first-class on Validation (TNIP-005) and indexed by Discover (TNIP-004). An implementation MAY layer Mesh atop existing storage substrates (Walrus, Filecoin PDP, Arweave, Codex, IPFS, custom) provided the receipt format and proof verification interface conform.

## 3. Motivation

Agents need somewhere to put their data — memory, knowledge bases, skill artifacts, intermediate state, work products. Today that "somewhere" is S3, Pinecone, Postgres-on-RDS, or a vendor's vector database. Decentralized storage primitives (Walrus, Filecoin PDP, Arweave, Codex, IPFS) are mature individually. None compose with agent identity (TNIP-001), agent payments (AP2/x402/MPP/ACP), or agent verification (TNIP-005). None have a discovery layer.

OAN Mesh specifies the veneer that makes existing storage primitives compose with the rest of the agent web. A Mesh-conformant blob has a content hash, a storage commitment with a defined retention horizon, a proof scheme that lets a client verify retrievability, a payment proof, and a node signature. These four invariants are the substrate for "agent-data hosting."

## 4. Specification

### 4.1 The MeshNodeCard

A Mesh node publishes a `MeshNodeCard` analogous to AgentCard. The card declares:

| Field | Required | Description |
|---|---|---|
| `did` | MUST | Mesh node DID. |
| `version` | MUST | Card version. |
| `endpoints` | MUST | HTTPS endpoints for `submit`, `retrieve`, `challenge`. |
| `proof_schemes` | MUST | List of supported proof schemes (e.g., `pdp-v1`, `por-redstuff-v1`, `arweave-v1`). |
| `retention_horizons` | MUST | List of supported retention durations (e.g., `[1d, 7d, 30d, 90d, 1y, perpetual]`). |
| `payment_endpoints` | MUST | Payment protocols accepted (`ap2`, `x402`, `mpp`, `acp`, `direct:tnzo`, etc.). |
| `pricing` | MUST | Pricing schedule per byte per retention horizon. |
| `signature` | MUST | Detached signature, JCS-canonicalized. |

The `MeshNodeCard` schema is at `spec/wire/mesh-node-card.schema.json`.

### 4.2 The AttestationRequest

A publisher submitting a blob sends an `AttestationRequest`:

| Field | Required | Description |
|---|---|---|
| `publisher_did` | MUST | DID of the publisher. |
| `blob_hash` | MUST | SHA-256 (minimum) or BLAKE3 of the blob, multibase-encoded. |
| `blob_size_bytes` | MUST | Size in bytes. |
| `retention_horizon` | MUST | Requested retention duration. |
| `replication_factor` | MUST | Minimum replication factor (default 3). |
| `proof_scheme` | MUST | Requested proof scheme from the node's supported list. |
| `payment_proof` | MUST | Reference to a payment per TNIP-001-AgentCard payment endpoints. |
| `metadata` | MAY | Application-level metadata (skill-id, agent-state-key, etc.). Indexed by Discover. |
| `signature` | MUST | Detached signature by the publisher's authentication key. |

### 4.3 The MeshReceipt

On accepting the blob, the node returns:

| Field | Required | Description |
|---|---|---|
| `mesh_node_did` | MUST | The node's DID. |
| `request_hash` | MUST | Hash of the `AttestationRequest`. |
| `blob_hash` | MUST | Echo of the publisher-supplied blob hash, after node-side verification. |
| `storage_commitment` | MUST | Signed promise to retain for `retention_horizon`. Includes start time, end time, replication factor, and proof scheme. |
| `proof_endpoint` | MUST | URL at which a client may challenge the node for proof of retrievability. |
| `issued_at` | MUST | ISO 8601 UTC. |
| `signature` | MUST | Detached signature by the Mesh node. |

The receipt is a first-class object on TNIP-005 Validation: a ValidationRecord MAY reference a MeshReceipt to attest "this work product is durably stored."

### 4.4 Retrieval

A client retrieves a blob via HTTP GET to the Mesh node's `retrieve` endpoint with the blob hash as a path parameter. The node:

- MUST return the blob bytes if the receipt is still within `storage_commitment`.
- MUST return HTTP 410 Gone if the receipt is past `storage_commitment`.
- MUST return HTTP 404 Not Found if the blob hash is unknown.
- MUST set `Content-Type` to `application/octet-stream` unless the publisher specified otherwise in metadata.
- MUST NOT return a blob whose computed hash does not match the requested hash.

### 4.5 Challenge / proof-of-retrievability

A client may challenge the node at any time within the storage commitment. The challenge protocol is per-`proof_scheme`:

- **`pdp-v1` (Proof of Data Possession).** The node proves it possesses the blob by computing a Merkle proof over a randomly-challenged byte range. Round-trip: 1. The full PDP protocol is per Filecoin PDP.
- **`por-redstuff-v1` (Proof of Retrievability via Red Stuff erasure coding).** The node proves it retains the erasure-coded fragments. The Red Stuff protocol is per Walrus.
- **`arweave-v1`.** The node proves it has stored the blob in the Arweave permaweb. Proof is the Arweave transaction ID and a Merkle proof over the Arweave block.

A node MAY support additional proof schemes. The schemes a node supports MUST be declared in its `MeshNodeCard.proof_schemes`.

### 4.6 Replacement, revocation, and subject redaction

- **Replacement.** A publisher MAY supersede an earlier blob by publishing a new blob with the same `metadata.application_key` and a higher version. The Mesh node retains both until the earlier receipt's `storage_commitment` expires.
- **Publisher revocation.** A publisher MAY revoke a blob before its commitment expires by submitting a signed `RevocationRequest`. The node SHOULD honor revocation but MAY decline if the blob is referenced by an unexpired ValidationRecord; in that case the node MUST publish a `RevocationDenied` response signed by the node.
- **Subject redaction.** A blob MAY be the subject of a redaction request from a party who is not the publisher (e.g., a data subject exercising deletion rights, a regulator issuing a takedown). A node MUST accept a `SubjectRedactionRequest` carrying:
  - The blob hash to redact.
  - A signed assertion of standing (a Verifiable Credential from a recognized issuer, a court order CID, or a regulator-DID-signed instruction).
  - An `initiator` field whose value is `subject` or `regulator` (distinguishing it from publisher-initiated revocation).

  The node MUST evaluate the request against its mirror policy (per TNIP-006 §4.6) and applicable law; on honoring, the node MUST replace the blob bytes with a zero-length tombstone, retain a redaction receipt (subject DID, asserted standing, timestamp, signature), and propagate the redaction event to peer nodes holding replicas. Subsequent retrieval MUST return HTTP 451 Unavailable For Legal Reasons. The redaction receipt is itself a Mesh-stored object, content-addressed and discoverable as evidence of the redaction having occurred.

  A node that declines a subject redaction MUST publish a signed `RedactionDenied` response with a reason code; the requester MAY appeal via a federation-level dispute (per TNIP-006).

### 4.7 Payment and pricing

The pricing schedule on `MeshNodeCard` is `bytes × duration → cost`. Pricing MUST be expressed in at least one of the OAN-recognized payment unit schemes (`tnzo:1e-18`, `usdc:1e-6`, `eth:1e-18`, etc.).

A node MUST NOT accept a blob whose `payment_proof` is invalid, expired, insufficient, or paid in an unaccepted unit. The node's verification of the payment proof is per the payment protocol's spec (AP2 mandate validation, x402 facilitator settle, MPP credential verification, etc.).

### 4.8 Replication and survival

A blob's `replication_factor` is the minimum number of independent operator domains across which the blob MUST be retrievable. A receipt with `replication_factor=3` from a node that does not coordinate with two additional independent nodes is non-conformant; such a node MUST NOT issue a receipt with `replication_factor=3` it cannot honor.

A Mesh implementation that runs only on a single operator's infrastructure is not OAN Mesh; it is a vendor's storage product with a Mesh-shaped API.

### 4.9 Vendor neutrality (normative)

A Mesh node MUST be implementable atop an existing storage substrate without a from-scratch storage build. Reference implementations include:

- A Walrus-backed implementation translating AttestationRequest → Walrus blob upload, returning a MeshReceipt with the Walrus storage commitment as the underlying proof.
- A Filecoin-PDP-backed implementation similarly.
- A custom RocksDB+erasure-coded implementation (the Tenzro reference).

The receipt format is the wire-level invariant; the underlying storage is implementation-specific.

## 5. Wire format

The schemas at:
- `spec/wire/mesh-node-card.schema.json`
- `spec/wire/attestation-request.schema.json`
- `spec/wire/mesh-receipt.schema.json`

## 6. Security considerations

**Single-operator capture.** A Mesh node that controls all replicas can hold blobs hostage. Mitigation: `replication_factor` MUST be ≥ 3 by default, distributed across independent operator domains.

**Replay of payment proof.** An adversary submits the same payment proof to multiple nodes. Mitigation: payment proofs are nonce-bound per the underlying payment protocol; a Mesh node MUST check the nonce against its local replay-protection store.

**Proof-scheme weakness.** A node claims to support a strong proof scheme but actually retains only a hash. Mitigation: clients MUST periodically challenge nodes during the storage commitment; a node that fails a challenge has its receipt invalidated.

**Pricing manipulation.** A node advertises low pricing to attract blobs, then refuses retrieval and absorbs the deposit. Mitigation: the storage commitment is on the wire; ValidationRecords (TNIP-005) bind the node to its commitment, and dispute resolution slashes a non-performant node.

**Privacy.** A Mesh blob is content-addressed; the hash leaks structure even if encrypted. Publishers SHOULD encrypt sensitive blobs before submission and store the encryption key out-of-band (or via a TEE-attested key release per TNIP-005).

**Censorship.** A Mesh node refuses to host content for non-protocol reasons (regulatory, reputational, geographic). Mitigation: replication across independent operator domains. A blob unavailable from one node SHOULD be retrievable from another.

## 7. Implementation notes

A reference Mesh prover demo is at `reference/mesh-prover/`. It demonstrates the PDP challenge/response loop without a full storage substrate.

The choice not to specify an underlying storage substrate is deliberate. Walrus, Filecoin, Arweave, Codex, IPFS, and custom substrates each have different durability/cost/throughput tradeoffs. OAN Mesh is the layer at which agent-data composition happens; the storage substrate is below it.

The reference Tenzro implementation uses RocksDB-backed local storage on validator nodes, erasure-coded with Reed–Solomon `k=4, m=2`, with PDP-v1 challenges. This is one valid implementation; nothing in the spec privileges it.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174.*
- IETF. *RFC 8785: JSON Canonicalization Scheme.*
- TNIP-001 OAN Resolver.
- TNIP-005 OAN Validation.

### 8.2 Informative

- Mysten Labs. *Walrus: Decentralized Blob Storage with Red Stuff Erasure Coding.* Sui mainnet 2025-03-25.
- Filecoin. *Proof-of-Data-Possession (PDP).*
- Arweave. *Arweave Yellow Paper.*
- Codex. *Codex Storage Protocol.*
- IPFS / Filecoin. *IPFS Whitepaper.*
- Reed, I.S., Solomon, G. *Polynomial Codes Over Certain Finite Fields.* 1960.
