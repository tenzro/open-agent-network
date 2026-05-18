# TNIP-017: OAN Settlement Substrate (TNZO Base Currency)

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

TNIP-017 defines the OAN canonical settlement substrate. TNZO is the native, divisible, unit-of-account asset on the Tenzro chain used to denominate fees, escrow, slashing, validator stake, and validation-record settlement bindings across the TNIP family. TNIP-017 specifies (a) the TNZO asset identifier (CAIP-19), (b) the canonical settlement-reference format used by TNIPs 005, 008, 013, 014, 015, 016, and 022, (c) the TNZO-base denomination rule (all OAN-native prices, fees, and stakes are expressed in TNZO smallest unit; secondary-currency denominations live in interop bindings TNIPs 018–022), and (d) the on-chain hooks (registries) any conforming implementation MUST expose for handle resolution (TNIP-007), identity DID resolution (TNIP-012), and validation-record posting (TNIP-005).

TNIP-017 does NOT specify a consensus mechanism, a node implementation, an SDK, an RPC surface, or a fee schedule. Those are properties of specific implementations. TNIP-017 specifies the wire-level economic substrate that the rest of the TNIP family settles against.

## 3. Motivation

Without a normatively specified base currency and settlement substrate, every other TNIP has to invent its own pricing, escrow, and slashing semantics. The cost of that gap is concrete:

1. **Currency-confusion bugs.** When an interop binding (Tempo USDC per TNIP-018, Canton CIP-56 per TNIP-019, EVM USDC per TNIP-020, SVM USDC per TNIP-021, x402 per TNIP-022) is mistaken for the canonical surface, prices, stakes, and slashing amounts become non-comparable. A `100` in one record is not a `100` in another.
2. **Reputation and stake non-comparability.** Validator stake denominated in different assets across providers cannot be summed, ranked, or compared, defeating the reputation primitive in TNIP-016 and the validator-set semantics in TNIPs 005 and 015.
3. **Fragmented validator economics.** Without a canonical unit, the slashing economics specified by TNIP-005 (optimistic mode dispute) cannot be made consistent across federated registries.

TNIP-017 pins TNZO as the OAN unit of account. Everything else is a translation. The protocol does not operate a canonical exchange between TNZO and other currencies; bridging and FX live in implementation profiles and in TNIPs 018–022.

## 4. Specification

### 4.1 TNZO asset identifier

TNZO is identified on the wire as a CAIP-19 asset reference. The OAN substrate is identified as a CAIP-2 chain reference.

| Property | Value |
|---|---|
| Native chain (CAIP-2) | `tn:mainnet`, `tn:testnet` |
| Native asset (CAIP-19, native form) | `tn:mainnet/native:tnzo`, `tn:testnet/native:tnzo` |
| EVM mirror chain (CAIP-2) | `eip155:<chain_id>` for the EVM-compatible Tenzro chain |
| EVM mirror asset (CAIP-19) | `eip155:<chain_id>/slip44:<coin_type>` |
| Decimals | 18 |
| Smallest unit | 1e-18 TNZO |

All wire amounts denominated in TNZO MUST be stringified non-negative integers in smallest unit. Floating-point representations MUST NOT be used. Implementations parsing TNZO amounts MUST refuse decimal points, scientific notation, leading `+`, and leading zeros (except the single string `"0"`).

The `tn:mainnet` and `tn:testnet` CAIP-2 identifiers are distinct chains for all wire purposes. A record referencing `tn:mainnet` and a record referencing `tn:testnet` MUST NOT be cross-linked, replayed, or treated as equivalent (§6).

### 4.2 Settlement reference

Every TNIP record that asserts "settled on the OAN substrate" MUST carry a `SettlementRef`:

| Field | Type | Required | Description |
|---|---|---|---|
| `chain` | string (CAIP-2) | MUST | The settlement chain. MUST be one of the values enumerated in §4.1. |
| `tx_hash` | string (0x-prefixed lowercase hex) | MUST | The settlement transaction hash. |
| `block_height` | integer (uint64) | MUST | The block height at which `tx_hash` was included. |
| `log_index` | integer (uint32) | MAY | The log index within `tx_hash` when the record binds to a specific log entry. |

A `SettlementRef` is content-addressable via `binding_id = SHA-256(JCS(SettlementRef))`. Cross-record linking (e.g., a TNIP-014 knowledge claim citing a TNIP-005 validation record that cites this settlement) uses the `binding_id` to detect equivalence across records.

### 4.3 TNZO-base denomination rule

When an OAN record is denominated in TNZO, it MUST use the smallest-unit integer-string form defined in §4.1. When an OAN record is denominated in another currency, it MUST use a CAIP-19 asset identifier paired with a smallest-unit integer-string amount in that asset's native precision. The two forms MUST NOT be mixed within a single price, fee, stake, or escrow field.

A record that asserts a price, fee, stake, or settlement amount MUST carry both:

| Field | Type | Required | Description |
|---|---|---|---|
| `amount` | string (decimal integer) | MUST | Smallest-unit non-negative integer. |
| `currency` | string (CAIP-19) | MUST | Asset identifier. For TNZO, one of the §4.1 forms. |

Any record that carries an `amount` without a `currency`, or a `currency` without an `amount`, is malformed and MUST be rejected. A relying party that observes a mixed-currency price field (e.g., a single string `"1.5 USDC + 0.2 TNZO"`) MUST refuse the record.

The canonical OAN unit of account is TNZO. Records denominated in TNZO are the default; records denominated in any other CAIP-19 asset are translations that belong to a binding profile (TNIPs 018–022). Implementations MUST NOT silently convert between TNZO and a secondary currency without an explicit interop binding referenced in the record.

### 4.4 On-chain hooks (registries)

TNIP-017 does NOT specify any application contract surface. It REQUIRES that any chain claiming TNIP-017 conformance expose three registries, each at a contract address pinned per chain in the implementation manifest:

| Registry | Specified by | Wire schema |
|---|---|---|
| Handle Registry | TNIP-007 §4.4 | `spec/wire/handle-registry.sol` |
| Identity / DID Registry | TNIP-012 §3 | DID resolution for `did:tn:*` |
| Validation Registry | TNIP-005 §5 | `spec/wire/validation-registry.sol` |

The Solidity ABIs at `spec/wire/handle-registry.sol` and `spec/wire/validation-registry.sol` are normative for the EVM mirror; equivalent surfaces with byte-identical semantics MUST exist on the native OAN substrate. A chain implementation that omits any of the three registries is non-conformant for TNIP-017.

A relying party MUST resolve registry addresses from the chain's implementation manifest, not by discovery. Discovery-based registry resolution is rejected as a substrate property (§6).

### 4.5 Validator stake denomination

Validator stake on the OAN substrate MUST be denominated in TNZO smallest unit. Slashing under TNIP-005 §6 (optimistic-mode dispute) MUST be computed and recorded in TNZO smallest unit. A validator-set entry that records stake in any other unit is non-conformant.

A relying party comparing validators across federated registries (TNIP-006) MAY assume stake amounts are directly comparable when both registries denominate in TNZO; cross-currency stake comparisons require an explicit FX reference and are out of scope for this spec.

### 4.6 Settlement-binding profile

A TNIP record that binds to an OAN settlement (a knowledge claim per TNIP-014, a marketplace receipt per TNIP-015, a consensus record per TNIP-016, a delegation per TNIP-013, a validation record per TNIP-005, etc.) MUST embed a `TenzroSettlementBinding` object with the following shape:

| Field | Type | Required | Description |
|---|---|---|---|
| `chain` | string (CAIP-2) | MUST | One of the §4.1 values. |
| `tx_hash` | string (0x-hex) | MUST | Settlement transaction hash. |
| `block_height` | integer (uint64) | MUST | Settlement block height. |
| `log_index` | integer (uint32) | MAY | Log index within the settlement transaction. |
| `amount` | string (decimal integer) | MUST | Settled amount in smallest unit. |
| `currency` | string (CAIP-19) | MUST | Asset identifier; TNZO for canonical settlements. |
| `binding_id` | string (multibase SHA-256) | MUST | `SHA-256(JCS({chain,tx_hash,block_height,log_index?}))` for cross-record linking. |
| `finalized` | boolean | MUST | `true` only after the finality-depth requirement in §6 is met. A record carrying `finalized=true` before the finality depth MUST be refused. |

Records that compose multiple settlement legs (e.g., a TNIP-015 marketplace receipt covering payment plus escrow release) MUST carry an array of `TenzroSettlementBinding` entries, one per leg, in the order specified by the composing TNIP.

### 4.7 Vendor neutrality (normative)

The protocol MUST NOT restrict the operation of OAN-substrate nodes to specific organizations. Any party operating a node that conforms to the registry surface in §4.4 and accepts TNZO-denominated fees is a conforming implementation. The protocol does not operate a canonical node implementation; multiple parallel implementations are expected.

The protocol MUST NOT pin a specific consensus mechanism, block time, fee schedule, RPC port, SDK package name, or environment variable in any TNIP. Those properties are implementation details and belong in implementation documentation, not in the standard.

## 5. Wire format

The `TenzroSettlementBinding` JSON Schema is at `spec/wire/tenzro-settlement-binding.schema.json`. The schema is normative; this section is illustrative.

```json
{
  /* CAIP-2 chain — MUST be one of tn:mainnet, tn:testnet,
     or eip155:<chain_id> for the EVM mirror. */
  "chain": "tn:mainnet",

  /* On-chain transaction hash. Lowercase, 0x-prefixed. */
  "tx_hash": "0x9a3c1f08b4e72d6a5f1c8e0b2d4a7f93c6e1b8d05a2f3c1e9b7d6a4f8c0e2b1d",

  /* Block height; MUST be a uint64 integer literal in JSON. */
  "block_height": 18234567,

  /* Optional; binds the settlement to a specific log within the tx. */
  "log_index": 3,

  /* Amount in TNZO smallest unit (1e-18 TNZO).
     Stringified integer; no decimal point, no scientific notation. */
  "amount": "1500000000000000000",

  /* CAIP-19 asset identifier; canonical OAN unit is TNZO native. */
  "currency": "tn:mainnet/native:tnzo",

  /* SHA-256 over JCS({chain,tx_hash,block_height,log_index?})
     in multibase base58btc encoding (z-prefixed). Used for
     cross-record settlement deduplication. */
  "binding_id": "z2sR4f9c1b8d0e2f3a4c5b6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6",

  /* MUST be false until the §6 finality-depth requirement is met. */
  "finalized": true
}
```

A binding denominated in a secondary currency (under a TNIP-018 / TNIP-019 / TNIP-020 / TNIP-021 / TNIP-022 interop profile) replaces `chain` and `currency` with the appropriate CAIP-2 / CAIP-19 identifiers and references the interop binding TNIP in the composing record. The shape of `TenzroSettlementBinding` is invariant across canonical and interop forms.

## 6. Security considerations

**Chain selection.** A record referencing `tn:mainnet` and a record referencing `tn:testnet` describe disjoint settlement domains. Implementations MUST refuse to cross-reference settlements across chains: a TNIP-014 knowledge claim asserting a `tn:testnet` settlement MUST NOT be accepted by a relying party that operates against `tn:mainnet`. A federated registry (TNIP-006) MUST tag every settlement-bound record with the source chain and MUST refuse cross-chain replays.

**Replay.** The pair `(chain, tx_hash)` uniquely identifies a settlement. Implementations MUST deduplicate records by `binding_id` (which derives from `chain`, `tx_hash`, `block_height`, and optional `log_index`). A second record asserting the same `binding_id` with a different payload MUST be treated as a conflict and surfaced as a `settlement_binding_conflict` error.

**Reorg.** A settlement MUST NOT be treated as final until the implementation's finality depth is reached. RECOMMENDED minimum finality depth on `tn:mainnet` is 12 blocks; implementations MAY require more. A record carrying `finalized=true` for a settlement whose `block_height` is within the finality window MUST be refused by the relying party. Implementations SHOULD re-resolve `block_height` and `tx_hash` against the current chain head when reading any settlement-bound record older than the finality window plus typical reorg depth.

**Registry pinning.** Handle, Identity, and Validation registry addresses MUST be pinned per chain in the implementation manifest. A relying party that discovers registry addresses at runtime (e.g., from a directory service or from a `.well-known/tn` endpoint other than the implementation's signed manifest) is vulnerable to substitution. The manifest MUST be signed by the implementation's release key and MUST pin contract addresses by chain id.

**Denomination confusion.** A record that carries `amount` without `currency`, or that mixes currencies in a single amount string, MUST be refused. Silent conversion between TNZO and a secondary currency by a relying party (without an explicit interop binding referenced in the record) is the §3 motivating bug class and MUST NOT occur.

**Smallest-unit overflow.** Amounts are uint256-bounded on the EVM mirror and uint128-or-larger on the native substrate. Implementations parsing `amount` MUST refuse values exceeding the substrate's representable range and MUST surface a typed `settlement_amount_overflow` error.

**TLS termination.** Settlement-bound records transported over HTTP MUST be retrieved over TLS 1.3 or later.

## 7. Implementation notes

Any node software that exposes the three TNIP-017 registries (§4.4), accepts TNZO-denominated fees, and emits settlement-bound records conforming to §4.6 is a conforming implementation. Conforming implementations are listed in the OAN implementation registry, not in this spec.

This spec is deliberately silent on consensus mechanism, finality model beyond the §6 minimum depth, RPC surface, SDK packaging, environment-variable conventions, and fee schedule. Those properties belong in implementation documentation. A TNIP that depends on TNIP-017 (any of TNIPs 005, 008, 013, 014, 015, 016, 022) MUST reference TNIP-017 by spec identifier; it MUST NOT reference any specific implementation's RPC URL, SDK package, or contract address.

The `TenzroSettlementBinding` shape is invariant across the canonical (TNZO) form and the interop (TNIPs 018–022) forms. A relying party implementation MAY use a single parser for all five forms by dispatching on the `chain` and `currency` CAIP identifiers.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- ChainAgnostic. *CAIP-2: Blockchain ID Specification.*
- ChainAgnostic. *CAIP-10: Account ID Specification.*
- ChainAgnostic. *CAIP-19: Asset Type and Asset ID Specification.*
- TNIP-005 OAN Validation.
- TNIP-007 OAN Handle Registry.
- TNIP-012 OAN Identity.
- `spec/wire/handle-registry.sol`.
- `spec/wire/validation-registry.sol`.

### 8.2 Informative

- TNIP-008 OAN Compute Marketplace.
- TNIP-013 OAN Delegation.
- TNIP-014 OAN Knowledge.
- TNIP-015 OAN Marketplace.
- TNIP-016 OAN Consensus.
- TNIP-018 OAN Tempo Binding.
- TNIP-019 OAN Canton Binding.
- TNIP-020 OAN EVM Binding.
- TNIP-021 OAN Solana Binding.
- TNIP-022 OAN x402 Binding.
