---
title: "The Open Agent Network Mesh Protocol"
abbrev: "OAN Mesh"
docname: draft-tenzro-network-mesh-00
category: std
date: 2026-05
ipr: trust200902
area: Applications and Real-Time
workgroup: Independent Submission
keyword:
  - agents
  - decentralized storage
  - content addressing
  - proof of retrievability
stand_alone: yes
pi: [toc, sortrefs, symrefs]
author:
  -
    ins: Tenzro Foundation Editorial Board
    name: Tenzro Foundation Editorial Board
    organization: Tenzro Foundation
    email: standards@tenzro.network
normative:
  RFC2119:
  RFC8174:
  RFC8785:
  RFC9110:
informative:
  RFC8615:
  WALRUS:
    title: "Walrus: Decentralized Blob Storage with Red Stuff Erasure Coding"
    target: https://walrus.xyz
    date: 2025
  FILECOIN-PDP:
    title: "Filecoin Proof-of-Data-Possession"
    target: https://filecoin.io
  ARWEAVE:
    title: "Arweave Yellow Paper"
    target: https://arweave.org
---

# Abstract

This document specifies the Open Agent Network (OAN) Mesh protocol. OAN Mesh defines a content-addressed, attested, paid hosting primitive for agent data. A Mesh node accepts a blob accompanied by an AttestationRequest (a signed claim from the publisher binding the blob to a DID, a retention horizon, and a payment proof) and returns a MeshReceipt (a signed binding of content hash, storage commitment, proof scheme, and node signature). A Mesh implementation MAY layer atop an existing decentralized storage substrate provided the receipt format and proof verification interface conform.

This document is one of a six-document family forming the OAN protocol family.

# Status of This Memo

This Internet-Draft is submitted in full conformance with the provisions of BCP 78 and BCP 79.

Internet-Drafts are working documents of the Internet Engineering Task Force (IETF). Note that other groups may also distribute working documents as Internet-Drafts. The list of current Internet-Drafts is at <https://datatracker.ietf.org/drafts/current/>.

Internet-Drafts are draft documents valid for a maximum of six months and may be updated, replaced, or obsoleted by other documents at any time. It is inappropriate to use Internet-Drafts as reference material or to cite them other than as "work in progress."

# Conventions and Definitions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as described in BCP 14 {{RFC2119}} {{RFC8174}} when, and only when, they appear in all capitals.

Terminology:

- **Mesh node**: A service operator that accepts blobs and produces MeshReceipts.
- **Publisher**: An agent or other DID-bearing entity that submits a blob.
- **Blob**: An opaque byte string identified by its content hash.
- **AttestationRequest**: A signed claim from a publisher submitting a blob.
- **MeshReceipt**: A signed binding from a Mesh node attesting the storage commitment.
- **Proof scheme**: A protocol for proving retrievability of a stored blob.
- **Retention horizon**: The duration for which the Mesh node commits to retain the blob.

# Introduction

Agents need somewhere to put their data — episodic memory, knowledge bases, skill artifacts, intermediate state, work products. Today this is typically S3, a vector database, or a relational database operated by a single vendor. Several decentralized storage primitives exist (Walrus {{WALRUS}}, Filecoin PDP {{FILECOIN-PDP}}, Arweave {{ARWEAVE}}, IPFS, Codex). None compose with agent identity, agent payments, or agent verification. None have a discovery or attestation layer.

OAN Mesh specifies the protocol veneer that makes existing storage primitives compose with the rest of the agent web. A Mesh-conformant blob has a content hash, a storage commitment with a defined retention horizon, a proof scheme that lets a client verify retrievability, a payment proof, and a signed receipt from the storing node. These four invariants are the substrate for "agent-data hosting" — independent of the underlying storage technology.

# Mesh Node Card

A Mesh node publishes a MeshNodeCard. The card declares:

| Field | Required | Description |
|---|---|---|
| `did` | MUST | Mesh node DID. |
| `version` | MUST | Card version. |
| `endpoints` | MUST | HTTPS endpoints for `submit`, `retrieve`, `challenge`. |
| `proof_schemes` | MUST | List of supported proof schemes. |
| `retention_horizons` | MUST | List of supported retention durations. |
| `payment_endpoints` | MUST | Payment protocols accepted. |
| `pricing` | MUST | Pricing schedule (bytes × duration). |
| `signature` | MUST | Detached signature, JCS-canonicalized. |

The card MAY be published at the well-known URI:

    https://<host>/.well-known/tn/mesh-node-card.json

Per {{RFC8615}}.

# AttestationRequest

A publisher submitting a blob sends an AttestationRequest:

| Field | Required | Description |
|---|---|---|
| `publisher_did` | MUST | DID of the publisher. |
| `blob_hash` | MUST | SHA-256 (minimum) or BLAKE3 of the blob, multibase-encoded. |
| `blob_size_bytes` | MUST | Size in bytes. |
| `retention_horizon` | MUST | Requested retention duration. |
| `replication_factor` | MUST | Minimum independent-domain replication. |
| `proof_scheme` | MUST | Requested proof scheme. |
| `payment_proof` | MUST | Reference to a payment per the publisher's payment endpoint. |
| `metadata` | MAY | Application-level metadata. |
| `signature` | MUST | Detached signature by the publisher. |

# MeshReceipt

On accepting the blob, the Mesh node returns:

| Field | Required | Description |
|---|---|---|
| `mesh_node_did` | MUST | The node's DID. |
| `request_hash` | MUST | Hash of the AttestationRequest. |
| `blob_hash` | MUST | Echo of the blob hash, after node-side verification. |
| `storage_commitment` | MUST | Signed promise: start time, end time, replication factor, proof scheme. |
| `proof_endpoint` | MUST | URL at which a client may challenge for proof of retrievability. |
| `issued_at` | MUST | RFC 3339 UTC. |
| `signature` | MUST | Detached signature by the Mesh node. |

# Retrieval

A client retrieves a blob via HTTP {{RFC9110}} GET to the Mesh node's `retrieve` endpoint with the blob hash as a path parameter. The node:

- MUST return the blob bytes if the receipt is still within the storage commitment.
- MUST return HTTP 410 Gone if the receipt is past its commitment.
- MUST return HTTP 404 Not Found if the blob hash is unknown.
- MUST set Content-Type to `application/octet-stream` unless the publisher specified otherwise in metadata.
- MUST NOT return a blob whose computed hash does not match the requested hash.

# Proof of Retrievability

A client may challenge the node at any time within the storage commitment. The challenge protocol is per-`proof_scheme`:

- **`pdp-v1`** (Proof of Data Possession). The node proves possession via a Merkle proof over a randomly-challenged byte range.
- **`por-redstuff-v1`** (Proof of Retrievability via Red Stuff erasure coding {{WALRUS}}). The node proves retention of erasure-coded fragments.
- **`arweave-v1`**. The node proves storage in the Arweave permaweb.

A node MAY support additional proof schemes. Schemes supported MUST be declared in the MeshNodeCard's `proof_schemes` field.

# Replication

A blob's `replication_factor` is the minimum number of independent operator domains across which the blob MUST be retrievable. A receipt with `replication_factor=3` from a node that does not coordinate with two additional independent operator domains is non-conformant; such a node MUST NOT issue a receipt with `replication_factor=3` it cannot honor.

# Payment

A node MUST NOT accept a blob whose payment proof is invalid, expired, insufficient, or paid in an unaccepted unit. The node's verification of the payment proof is per the underlying payment protocol's specification.

# Vendor Neutrality

A Mesh node MUST be implementable atop an existing storage substrate without a from-scratch storage build. Reference implementation paths include:

- A Walrus-backed implementation translating AttestationRequest → Walrus blob upload, returning a MeshReceipt with the Walrus storage commitment as the underlying proof.
- A Filecoin-PDP-backed implementation similarly.
- A custom RocksDB-with-erasure-coding implementation.

The receipt format is the wire-level invariant. The underlying storage is implementation-specific.

# Security Considerations

## Single-Operator Capture

A Mesh node controlling all replicas can hold blobs hostage. Mitigation: `replication_factor` ≥ 3 by default, distributed across independent operator domains. Publishers SHOULD verify that the node's claimed replication is structurally independent.

## Replay of Payment Proof

An adversary submits the same payment proof to multiple nodes. Mitigation: payment proofs are nonce-bound per the underlying payment protocol; a Mesh node MUST check the nonce against its replay-protection store.

## Proof-Scheme Weakness

A node claims to support a strong proof scheme but actually retains only a hash. Mitigation: clients MUST periodically challenge nodes during the storage commitment; a node failing a challenge has its receipt invalidated.

## Pricing Manipulation

A node advertises low pricing to attract blobs, then refuses retrieval. Mitigation: storage commitment is on the wire; an external dispute mechanism (out of scope for this document) may slash a non-performant node.

## Privacy

A content-addressed blob's hash leaks structure even if encrypted. Publishers SHOULD encrypt sensitive blobs before submission and store encryption keys out-of-band.

## Censorship

A Mesh node refuses to host content for non-protocol reasons. Mitigation: replication across independent operator domains; a blob unavailable from one node SHOULD be retrievable from another.

# IANA Considerations

This document requests no IANA actions for the protocol itself. The `application/oan-mesh-receipt+json` MIME type may be requested in a future revision.

# References

## Normative References

- {{RFC2119}}
- {{RFC8174}}
- {{RFC8785}}
- {{RFC9110}}

## Informative References

- {{RFC8615}}
- {{WALRUS}}
- {{FILECOIN-PDP}}
- {{ARWEAVE}}

# Acknowledgments

The OAN protocol family is the work of an open editorial process. Contributors and reviewers are acknowledged in the working group's acknowledgments section.
