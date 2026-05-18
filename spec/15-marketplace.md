# TNIP-015: OAN Marketplace

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

OAN Marketplace specifies the wire-level discovery, quoting, and settlement surface by which a buyer (typically an agent) discovers, prices, pays for, and takes delivery of a seller's offer — an agent skill invocation, a compute job, a data query, or an inference request. The marketplace is a thin composition layer: it does not redefine what an offer is (TNIP-008 carries that surface as `ProviderCard` / `ModelOffering`), it does not redefine how prices are negotiated over HTTP (TNIP-022 x402 carries that), and it does not redefine settlement (TNIP-017 is the TNZO base; TNIP-018/019/020/021/022 are OPTIONAL chain or rail bindings). The spec defines three wire records — `MarketplaceCatalog`, `MarketplaceQuote`, `MarketplaceReceipt` — and a normative sequence binding them to TNIP-001 (Resolver) discovery, TNIP-005 (Validation) for consequential outputs, and TNIP-012 / TNIP-013 for identity-bound and policy-bound buying authority. No party operates a canonical marketplace; sellers expose catalogs at their own resolver-discoverable endpoint and aggregators, if they exist, are non-canonical compositions over those catalogs.

## 3. Motivation

The agent web needs a market. Buyers need to discover sellers without subscribing to a vendor catalog. Sellers need to advertise without listing on a canonical exchange. The price-discovery handshake needs to be wire-typed so that two agents that have never met can transact in one round trip and produce an auditable receipt.

The components already exist in OAN. TNIP-001 carries discovery. TNIP-008 describes what is being sold. TNIP-022 carries the HTTP 402 challenge-and-pay handshake. TNIP-017 defines the settlement unit. TNIP-005 defines the validation envelope for consequential outputs. TNIP-012 carries the buyer and seller identities, and TNIP-013 carries the buyer's spending policy and where it MUST be enforced.

What is missing is the typed shape of the marketplace surface itself — the catalog the buyer reads, the quote the seller signs, and the receipt produced on settlement. Without these, every seller invents a bespoke listing format and every buyer writes a bespoke parser; the marketplace becomes a vendor surface rather than a protocol. TNIP-015 closes that gap with three records and a sequence, and defers everything else to the composed TNIPs.

## 4. Specification

### 4.1 Marketplace surface (catalog + quote + receipt)

A conforming marketplace surface comprises exactly three wire interactions:

| Interaction | Direction | Record exchanged | TNIP composition |
|---|---|---|---|
| Catalog read | Buyer → Seller | `MarketplaceCatalog` (signed by seller) | Discovered via TNIP-001 `marketplace_endpoint` on the seller's AgentCard. |
| Quote request | Buyer → Seller, Seller → Buyer | `MarketplaceQuote` (signed by seller) | Bound to the buyer's DID per TNIP-012; price-and-pay handshake per TNIP-022. |
| Settlement and receipt | Buyer → seller, Seller → Buyer | `MarketplaceReceipt` (signed by seller) | Settlement per TNIP-017 (TNZO base) or an OPTIONAL binding profile (TNIP-018/019/020/021/022). Validation per TNIP-005 §4.8a. |

A seller that exposes a catalog but cannot produce a signed quote for a listed offer is non-conformant. A seller that accepts settlement without producing a signed receipt is non-conformant. A buyer that consumes a receipt for a consequential output without verifying the bound TNIP-005 ValidationRecord is non-conformant per TNIP-005 §4.8a.

### 4.2 The MarketplaceCatalog wire record

A `MarketplaceCatalog` is a thin signed index of offers. It does not duplicate the TNIP-008 offer descriptors; it references them by URI. The full JSON Schema is at `spec/wire/marketplace-catalog.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `catalog_id` | string | MUST | UUIDv4 or multibase-encoded content hash. Stable identifier for this catalog snapshot. |
| `seller_did` | string (DID) | MUST | Seller's DID per TNIP-012. The DID's `IdentityRecord` MUST be resolvable. |
| `entries` | array | MUST | Catalog entries (§4.2.1). The empty array is permitted and indicates the seller temporarily has no available offers. |
| `currencies_accepted` | array (CAIP-19) | MUST | Settlement units the seller will accept on quotes referenced by this catalog. MUST include the TNZO native asset identifier per TNIP-017 unless the seller publishes a documented exclusion. |
| `payment_protocols` | array | MUST | Payment-protocol tokens the seller will accept. Each MUST resolve to a TNIP binding profile (`x402`, `tempo`, `tenzro-native`, `evm`, `solana`, `canton`). |
| `issued_at` | string (ISO 8601 UTC) | MUST | When this catalog was signed. |
| `expires_at` | string (ISO 8601 UTC) | MUST | When this catalog MUST be re-resolved. RECOMMENDED bound: 1 hour. |
| `signature` | object | MUST | Detached signature by the seller over the JCS canonicalization of this record with `signature` removed. |

Canonical serialization for signing is JCS (RFC 8785). Hybrid signatures (Ed25519 + ML-DSA-65) per TNIP-012 §4.5 are normative for catalogs issued after the PQ cutover date.

#### 4.2.1 Catalog entries

Each `entries[]` item is a thin descriptor binding a catalog row to a TNIP-008 offer:

| Sub-field | Required | Description |
|---|---|---|
| `entry_id` | MUST | Catalog-local identifier. Buyers reference this in quote requests. |
| `offer_ref` | MUST | URI of the TNIP-008 `ProviderCard` and `ModelOffering` (or equivalent skill / data offer descriptor) being sold. MUST be resolvable at quote time. |
| `offer_kind` | MUST | One of `skill_invocation`, `compute_job`, `data_query`, `inference_request`. The token bounds what the buyer is paying for; further structure lives on the referenced offer. |
| `indicative_price` | MAY | Non-binding price hint in one of the seller's accepted currencies. Useful for ranking; a binding price requires a quote. |
| `validation_required` | MUST | Boolean. If `true`, every receipt produced for this entry MUST embed a TNIP-005 ValidationRecord (see §4.6). |
| `extensions` | MAY | Arbitrary seller-defined metadata. MUST NOT carry pricing semantics; pricing is normative-only via quote. |

A relying party that observes a catalog entry without a resolvable `offer_ref` MUST refuse to quote against that entry.

### 4.3 The MarketplaceQuote wire record

A `MarketplaceQuote` is the signed, time-bounded, buyer-bound price binding. The full JSON Schema is at `spec/wire/marketplace-quote.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `quote_id` | string | MUST | UUIDv4. Stable identifier for this quote. |
| `catalog_id` | string | MUST | The `catalog_id` of the catalog the buyer read. The catalog MUST resolve and MUST NOT have expired at quote-signing time. |
| `entry_id` | string | MUST | The catalog entry being quoted. |
| `offer_ref` | string (URI) | MUST | Copied from the catalog entry. Quote signature binds the offer the buyer believed it was buying. |
| `seller_did` | string (DID) | MUST | Copied from the catalog. |
| `buyer_did` | string (DID) | MUST | The buyer's DID per TNIP-012. The quote is non-transferable; a different DID presenting this quote at payment time MUST be refused. |
| `amount` | string (decimal) | MUST | Binding price in the unit identified by `currency`. |
| `currency` | string (CAIP-19) | MUST | Settlement unit. MUST be one of the catalog's `currencies_accepted`. |
| `payment_protocol` | string | MUST | One of the catalog's `payment_protocols`. Selects the TNIP binding profile that governs the payment handshake. |
| `payment_endpoint` | string (URI) | MUST | Where the buyer presents the payment instrument under the chosen protocol. For `x402`, the URL the buyer requests with the `PAYMENT-SIGNATURE` header per TNIP-022. For non-HTTP protocols, the endpoint convention of the binding profile applies. |
| `expires_at` | string (ISO 8601 UTC) | MUST | When this quote MUST NOT be paid against. RECOMMENDED bound: 5 minutes. |
| `nonce` | string | MUST | Base64url 16-byte randomness. Quote replay protection. |
| `extensions` | MAY | Seller-defined metadata. MUST NOT alter price, currency, or payment binding. |
| `signature` | object | MUST | Detached signature by the seller over the JCS canonicalization of this record with `signature` removed. |

A buyer that presents a quote past `expires_at` MUST be refused. A buyer that presents the same `(quote_id, nonce)` twice MUST be refused on the second presentation. A seller that accepts payment whose protocol or amount differs from the quoted protocol or amount is non-conformant.

### 4.4 The MarketplaceReceipt wire record

A `MarketplaceReceipt` is the seller-signed proof that settlement occurred and that delivery (or a delivery commitment) was made. The full JSON Schema is at `spec/wire/marketplace-receipt.schema.json`. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `receipt_id` | string | MUST | UUIDv4. |
| `quote_id` | string | MUST | The `quote_id` this receipt settles. |
| `quote_hash` | string | MUST | Multibase-encoded JCS-canonicalization hash of the full quote record (with `signature`). Binds the receipt to the exact quote bytes. |
| `buyer_did` | string (DID) | MUST | Copied from the quote. |
| `seller_did` | string (DID) | MUST | Copied from the quote. |
| `settlement` | object | MUST | Settlement leg (§4.5). |
| `delivery` | object | MUST | Delivery reference (§4.4.1). |
| `validation_record_ref` | string (URI) | MUST-if `validation_required=true` on the catalog entry | URI of the TNIP-005 ValidationRecord covering this delivery. See §4.6. |
| `issued_at` | string (ISO 8601 UTC) | MUST | When the seller signed this receipt. |
| `signature` | object | MUST | Detached signature by the seller over the JCS canonicalization of this record with `signature` removed. |

#### 4.4.1 Delivery reference

The `delivery` object describes what was returned to the buyer:

| Sub-field | Required | Description |
|---|---|---|
| `delivery_mode` | MUST | One of `inline`, `transport_ref`, `commitment`. `inline` returns the work product within the receipt envelope (bounded to 8 KB); `transport_ref` returns a URI the buyer fetches separately; `commitment` returns a content hash for an out-of-band delivery channel. |
| `payload` | MUST-if `inline` | The work product, structured per the offer descriptor. |
| `transport_ref` | MUST-if `transport_ref` | URI of the work product. SHOULD be authenticated against `buyer_did` at fetch time. |
| `content_hash` | MUST-if `commitment` | Multibase-encoded hash of the work product, bound by the receipt signature. |

### 4.5 Settlement

Settlement is in TNZO per TNIP-017 by default. The `settlement` object on the receipt MUST resolve to a verifiable settlement record under the protocol named in the quote's `payment_protocol`:

| Sub-field | Required | Description |
|---|---|---|
| `protocol` | MUST | Copied from `MarketplaceQuote.payment_protocol`. |
| `settlement_txid` | MUST | Protocol-specific transaction identifier. For TNIP-017 OAN-native settlement, the OAN transaction hash. For x402 (TNIP-022), the facilitator-reported settlement reference. For tempo (TNIP-018), evm (TNIP-020), solana (TNIP-021), canton (TNIP-019), the chain-specific identifier. |
| `amount` | MUST | Settled amount; MUST equal the quoted `amount`. |
| `currency` | MUST | Settled unit; MUST equal the quoted `currency`. |
| `settled_at` | MUST | ISO 8601 UTC. |

Binding profiles for alternate settlement rails are OPTIONAL. A seller MAY advertise multiple payment protocols on a single catalog; a buyer chooses one at quote request time. No profile is preferred at the protocol layer; ordering is a buyer-side product choice. A seller that accepts a non-TNZO settlement currency MUST ensure the currency is honored downstream by its own accounting; the protocol does not perform cross-asset conversion.

### 4.6 Validation binding

When a catalog entry has `validation_required=true`, the receipt for every settled quote against that entry MUST embed a `validation_record_ref` resolving to a TNIP-005 ValidationRecord covering the delivered work. Verification follows TNIP-005 §4.3–§4.6 for the declared mode and TNIP-005 §4.7 for the settlement leg, which MUST bind to this receipt's `settlement.settlement_txid`.

Per TNIP-005 §4.8a, the buyer is a relying party. For consequential outputs — paid inference whose result drives downstream agent action, paid data ingested into a knowledge graph, paid skill invocations whose side effects bind the buyer — the buyer MUST demand a ValidationRecord and MUST refuse to act on the delivery if a record is not produced. A buyer that consumes consequential output without a ValidationRecord is non-conformant per TNIP-005.

Sellers SHOULD set `validation_required=true` for all consequential offer kinds (`inference_request`, `data_query` over signal data, `compute_job` whose output is consumed downstream). Setting `validation_required=false` for these kinds is permitted but shifts the burden to the buyer's relying-party check at consumption time.

### 4.7 Identity and policy composition

The buyer MUST be a TNIP-012 identity. A quote bound to a `buyer_did` whose `IdentityRecord` does not resolve, or whose `lifecycle_state` is not `active`, MUST be refused at payment time.

Where the buyer is a `delegated_agent` or `autonomous_agent` per TNIP-012 §4.1, the buyer's signing material MUST be policy-enforcing per TNIP-013 §4.1.3. The settlement transaction binding the receipt MUST have been signed under a TNIP-013-installed validator module (on EVM, an ERC-7579 validator; on SVM, an equivalent program-derived signer; on the OAN substrate, a consensus-mediated typed transaction). A seller that observes a settlement signed from a delegated-agent account without an installed validator module SHOULD refuse the payment as out-of-policy.

Off-chain pre-validation of the buyer's spending policy by the seller is RECOMMENDED defense-in-depth but is NOT the primary control surface. The primary control is the signer-side enforcement on the buyer side per TNIP-013.

### 4.8 Discovery

A seller advertises its marketplace surface by publishing a `marketplace_endpoint` field on its AgentCard per TNIP-001. The field is a URI under the seller's authority. The canonical convention is:

```
https://<seller-authority>/.well-known/tn/marketplace/<seller-did-suffix>
```

A GET against this URI MUST return the seller's current `MarketplaceCatalog`. The endpoint MUST be served over TLS 1.3 or later.

A buyer discovers sellers via the standard TNIP-001 resolution path (resolve seller DID → AgentCard → `marketplace_endpoint` → catalog) and via TNIP-004 Discover queries that match offer kinds. The protocol does not operate a canonical seller index.

### 4.9 Vendor neutrality (normative)

No party operates a canonical marketplace, a canonical catalog aggregator, or a canonical seller registry. Sellers MUST expose their catalogs at their own resolver-discoverable endpoint. Aggregators that compose multiple seller catalogs MAY exist and MAY publish a `MarketplaceCatalog` whose `entries[].offer_ref` URIs reference offers across multiple `seller_did` values; such aggregators are non-canonical compositions over the direct-to-seller protocol and a relying party MAY treat the aggregator's signature as a routing convenience but MUST verify the originating seller's signature on the resulting quote.

The protocol does not designate preferred payment protocols, preferred settlement currencies beyond the TNZO base of TNIP-017, preferred validation backends, or preferred catalog hosts. The protocol does not enumerate specific offer kinds beyond the four tokens defined in §4.2.1; richer taxonomies are extensions and MUST live in TNIP-008 offer descriptors, not in the catalog.

An implementation that hard-codes a single payment protocol, a single settlement currency, or a single seller authority is non-conformant.

## 5. Wire format

The three JSON Schemas are at `spec/wire/marketplace-catalog.schema.json`, `spec/wire/marketplace-quote.schema.json`, and `spec/wire/marketplace-receipt.schema.json`. The schemas are normative; this section is illustrative.

**MarketplaceCatalog:**

```json
{
  "catalog_id": "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d",
  "seller_did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "entries": [
    {
      "entry_id": "macro-regime-q1",
      "offer_ref": "https://seller.example/.well-known/tn/offers/macro-regime-q1",
      "offer_kind": "data_query",
      "validation_required": true
    }
  ],
  "currencies_accepted": [
    "tenzro:mainnet/native:tnzo"
  ],
  "payment_protocols": ["tenzro-native", "x402"],
  "issued_at": "2026-05-18T00:00:00Z",
  "expires_at": "2026-05-18T01:00:00Z",
  "signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "verificationMethod": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1",
    "proofValue": "z4kBQ4..."
  }
}
```

**MarketplaceQuote:**

```json
{
  "quote_id": "9d8e7f6c-5b4a-4938-a271-160534928172",
  "catalog_id": "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d",
  "entry_id": "macro-regime-q1",
  "offer_ref": "https://seller.example/.well-known/tn/offers/macro-regime-q1",
  "seller_did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "buyer_did": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d",
  "amount": "0.0500",
  "currency": "tenzro:mainnet/native:tnzo",
  "payment_protocol": "tenzro-native",
  "payment_endpoint": "https://seller.example/tn/marketplace/pay/9d8e7f6c",
  "expires_at": "2026-05-18T00:05:00Z",
  "nonce": "Y2F0YWxvZ3VlLXJhbmRvbS0xNg",
  "signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "verificationMethod": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1",
    "proofValue": "z3jXa9..."
  }
}
```

**MarketplaceReceipt:**

```json
{
  "receipt_id": "f0e1d2c3-b4a5-4968-9778-0a1b2c3d4e5f",
  "quote_id": "9d8e7f6c-5b4a-4938-a271-160534928172",
  "quote_hash": "z9hBkN...",
  "buyer_did": "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d",
  "seller_did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "settlement": {
    "protocol": "tenzro-native",
    "settlement_txid": "0xabc123...",
    "amount": "0.0500",
    "currency": "tenzro:mainnet/native:tnzo",
    "settled_at": "2026-05-18T00:03:21Z"
  },
  "delivery": {
    "delivery_mode": "transport_ref",
    "transport_ref": "https://seller.example/tn/deliveries/f0e1d2c3"
  },
  "validation_record_ref": "https://seller.example/.well-known/tn/validation/f0e1d2c3",
  "issued_at": "2026-05-18T00:03:22Z",
  "signature": {
    "type": "HybridEd25519MlDsa65Signature2026",
    "verificationMethod": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1",
    "proofValue": "z2vR0M..."
  }
}
```

Sequence (vendor-neutral):

```
Buyer                                   Seller
  │  resolve seller DID (TNIP-001)        │
  │  ──────────────────────────────────►  │
  │  AgentCard.marketplace_endpoint       │
  │  ◄──────────────────────────────────  │
  │                                       │
  │  GET marketplace_endpoint             │
  │  ──────────────────────────────────►  │
  │  200 OK MarketplaceCatalog            │
  │  ◄──────────────────────────────────  │
  │                                       │
  │  POST quote { entry_id, buyer_did }   │
  │  ──────────────────────────────────►  │
  │  200 OK MarketplaceQuote              │
  │  ◄──────────────────────────────────  │
  │                                       │
  │  Pay per quote.payment_protocol       │
  │  (TNIP-017 / 018 / 020 / 021 / 022)   │
  │  ──────────────────────────────────►  │
  │  Settle on chosen rail                │
  │                                       │
  │  MarketplaceReceipt + ValidationRecord│
  │  ◄──────────────────────────────────  │
```

## 6. Security considerations

**Catalog spoofing (fake-seller advertising).** An adversary publishes a catalog claiming a `seller_did` it does not control. Mitigation: the catalog is signed; verifiers MUST resolve `seller_did` per TNIP-012, fetch the seller's verification methods, and verify the catalog signature before treating any entry as offered by the asserted seller. Aggregator catalogs propagate this property by signing only the index and requiring per-entry seller signatures on the resulting quotes.

**Quote replay.** A captured quote is replayed against a different buyer or after expiry. Mitigation: `buyer_did` binds the quote to one buyer; `expires_at` bounds the window; `(quote_id, nonce)` MUST be rejected on second presentation. Sellers MUST enforce a single-use ledger over `(quote_id, nonce)` until `expires_at`.

**Payment-without-delivery.** A seller accepts settlement and refuses to deliver, or delivers garbage. Mitigation: catalog entries marked `validation_required=true` produce receipts that MUST embed a TNIP-005 ValidationRecord; the buyer's relying-party obligation under TNIP-005 §4.8a is to refuse to act on undelivered or unverified output. For `validation_required=false` entries the buyer SHOULD escrow settlement via a binding profile that supports atomic delivery-versus-payment where one is available; the protocol does not mandate a single escrow mechanism.

**Price-oracle manipulation.** A seller's quote prices a unit using an external oracle that the adversary has manipulated. Out of scope at the protocol layer: the marketplace surface does not opine on how a seller derives `amount`. Sellers that price against external oracles SHOULD bind the oracle attestation into the quote via a TNIP-005 ValidationRecord or an out-of-band attestation referenced from `extensions`.

**Buyer policy bypass.** A buyer's spending policy is enforced only at an off-chain pre-validation layer, and the buyer's signer routes around it. Mitigation: per §4.7 and per TNIP-013 §4.1.3, the buyer's signing material MUST be policy-enforcing. Sellers SHOULD refuse settlement signed from delegated-agent accounts whose validator-module installation cannot be verified on the settlement chain. This addresses the failure mode named in OWASP Agentic Top 10 risk #1 (Excessive Agency).

**Catalog freshness and stale quotes.** A buyer reads a stale catalog and requests a quote on a withdrawn offer. Mitigation: `catalog_id` and `expires_at` bind freshness; a seller MAY refuse to quote against an `entry_id` not present in its current catalog. The seller's catalog signing key compromise reduces to the standard key-compromise problem and is addressed by TNIP-012's PluggableSigner guidance.

**TLS termination.** All catalog, quote, and receipt transports over HTTP MUST be retrieved over TLS 1.3 or later.

## 7. Implementation notes

A minimum-viable marketplace seller is approximately 900 lines: a `MarketplaceCatalog` builder, a JCS canonicalizer, a TNIP-012 signer (hybrid Ed25519 + ML-DSA-65), a quote issuer that binds `buyer_did` and enforces a single-use ledger over `(quote_id, nonce)`, a payment-protocol dispatcher (a thin shim per TNIP binding profile the seller chooses to support), a delivery dispatcher, and a receipt issuer that optionally constructs a TNIP-005 ValidationRecord.

A minimum-viable buyer is approximately 600 lines: a TNIP-001 resolver, a catalog fetcher, a quote requester, a payment dispatcher honoring the quote's `payment_protocol`, a receipt verifier, and a TNIP-005 verifier consulted when `validation_record_ref` is present.

The four `offer_kind` tokens defined in §4.2.1 are the only normative kinds. Implementations SHOULD treat the offer descriptor at `offer_ref` as authoritative for the operational shape of the work; the kind token is for catalog filtering, not for typing the delivery payload. Implementations that need finer-grained kinds SHOULD extend the offer descriptor via TNIP-008, not the marketplace catalog.

Implementations are encouraged to expose the marketplace endpoint at `/.well-known/tn/marketplace/<seller-did-suffix>` alongside the TNIP-001 `/.well-known/tn/agent-card/` and TNIP-012 `/.well-known/tn/identity-record/` retrieval interfaces, so a buyer that has resolved one record at a seller's authority can locate the other two by path convention.

Aggregators that compose seller catalogs into a single index are a permitted product surface but are not standardized by this spec. An aggregator's catalog signature attests to the index composition only; per-entry trust still flows from the originating seller's signature on the resulting quote.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- W3C. *Decentralized Identifiers (DIDs) v1.0.* W3C Recommendation, 2022.
- TNIP-001 OAN Resolver.
- TNIP-005 OAN Validation.
- TNIP-008 OAN Compute.
- TNIP-012 OAN Identity.
- TNIP-013 OAN Delegation.
- TNIP-017 OAN Tenzro Binding (TNZO settlement).
- TNIP-022 OAN x402 Binding.

### 8.2 Informative

- TNIP-004 OAN Discover.
- TNIP-018 OAN Tempo Binding.
- TNIP-019 OAN Canton Binding.
- TNIP-020 OAN EVM Binding.
- TNIP-021 OAN Solana Binding.
- ChainAgnostic. *CAIP-2: Blockchain ID Specification.*
- ChainAgnostic. *CAIP-19: Asset Type and Asset ID Specification.*
- OWASP. *Agentic Security Top 10.* 2026.
