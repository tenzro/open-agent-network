# TNIP-021: SVM Interop Binding (Identity Mirror & Signer-Side Enforcement)

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

TNIP-021 defines how OAN identity (TNIP-012), delegation (TNIP-013), and settlement (TNIP-017) records bind to Solana and other SVM-compatible chains. The binding has two layers. The first is an OPTIONAL **R8004 identity mirror** — soulbound SPL Token-2022 NFTs (NonTransferable + MetadataPointer + TokenMetadata extensions) that publish `did:tn:` → owner-address bindings as a cross-chain discovery aid. The second is a NORMATIVE **signer-side enforcement model** — implementations using on-chain custody programs MUST gate every outbound CPI through a PDA-owned spending-limit, session-key, and guardian-quorum check. Off-chain pre-validation is defense-in-depth only. TNIP-021 is OPTIONAL as a whole; where adopted, the signer-side enforcement rule of §4.4 is MANDATORY.

## 3. Motivation

SVM smart accounts ("smart wallets") are implemented as on-chain programs owning a program-derived address (PDA) per user. The Grok and Bankr agent drains of May 2026 made the failure mode explicit on every runtime that hosts an autonomous signer: an off-chain spending-policy resolver is bypassed the moment the signer key is captured, because the validator sees only a well-formed transaction and has no view into the resolver's verdict.

The wire-level fix on SVM is the same shape as on EVM (TNIP-020): move enforcement into the runtime by way of program-derived signing authority. Every outbound CPI MUST be signed by the user's custody-program PDA, and the program MUST validate the inner instruction against on-chain config — per-tx ceilings, rolling-window daily ceilings, target-program allowlists, instruction-discriminator allowlists, validity windows, and guardian-quorum signatures for high-privilege operations — before re-signing. Because the PDA holds the only authority over the user's token accounts, an attacker who captures session keys cannot route around the program.

TNIP-021 pins this enforcement model so that any OAN-compliant SVM custody — Anchor-based, native, or otherwise — exposes one auditable surface for relying parties. The R8004 identity mirror is a separate, optional layer that helps cross-chain discovery and explorer UX; it is not the source of truth and is not the enforcement boundary.

## 4. Specification

### 4.1 CAIP identifiers

CAIP-2 chain identifiers MUST be used wherever a chain is named in OAN wire records bound to SVM.

| Chain | CAIP-2 identifier |
|---|---|
| Solana mainnet | `solana:5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc` |
| Solana devnet | `solana:EtWTRABZaYq6iMfeYKouRu166VU2xqa1` |
| Other SVM deployments (Eclipse, etc.) | per the deployment's CAIP-2 registration |

Asset identifiers MUST use CAIP-19 (e.g., `solana:5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc/token:EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v` for USDC on Solana mainnet).

### 4.2 R8004 identity mirror (OPTIONAL)

An OAN identity per TNIP-012 MAY be mirrored on an SVM chain as an SPL Token-2022 mint configured as a soulbound NFT. One mint corresponds to one `did:tn:`. The mirror is OPTIONAL discovery infrastructure; the canonical `IdentityRecord` lives on the OAN substrate per TNIP-012 §4.10.

The mint MUST be configured with the following SPL Token-2022 extensions:

| Extension | Requirement |
|---|---|
| `NonTransferable` | MUST be enabled. Enforces the soulbound semantic (§4.3). |
| `MetadataPointer` | MUST be set to the mint itself (self-referential) when `TokenMetadata` is co-located on the mint, or to a separate metadata account otherwise. |
| `TokenMetadata` | MUST be present and carry the fields below. |

The `TokenMetadata` extension fields:

| Field | Value |
|---|---|
| `name` | The `did:tn:` string (the full DID, including the method prefix). |
| `symbol` | `OAN`. |
| `uri` | MAY be the empty string, or MAY point to the AgentCard CID per TNIP-001. When non-empty, the URI MUST resolve over TLS 1.3 or later. |
| `additional_metadata` | MAY include `oan_class` (one of `human`, `delegated_agent`, `autonomous_agent` per TNIP-012 §4.1), `oan_identity_record_hash` (hex-encoded SHA-256 of the JCS canonicalization of the canonical `IdentityRecord`), and `oan_kyc_tier` (decimal string `0`-`3`). |

The mint authority MAY be a guardian-controlled key, a guardian-quorum-controlled multisig, or a custody-program PDA. The freeze authority MUST be set whenever guardian-initiated recovery (TNIP-012 §4.6) is enabled on the corresponding identity; the freeze authority's holder is the guardian or its quorum.

The R8004 mirror program ID is NOT pinned by this spec. Implementations MUST declare the program ID in their deployment documentation. Relying parties MUST verify the on-chain mint configuration against the canonical TNIP-012 `IdentityRecord` before trusting the mirror as evidence of identity.

### 4.3 Soulbound semantics

The SPL Token-2022 `NonTransferable` extension is NORMATIVE for R8004 mints. The SVM runtime's extension processor MUST reject any `TokenInstruction` that attempts to transfer ownership of a mint carrying the extension, including `Transfer`, `TransferChecked`, and any future transfer-shaped instruction added to the SPL Token-2022 program.

A relying party encountering an R8004 mint whose owner does not match the address asserted by a counterparty MUST treat the mismatch as a class-binding failure and MUST refuse to transact on the basis of the mirror alone. The canonical TNIP-012 `IdentityRecord` and its OAN-substrate revocation cascade remain authoritative.

### 4.4 Signer-side enforcement (NORMATIVE)

**This section is the load-bearing claim of TNIP-021. All other sections are subordinate to it.**

When an OAN delegation (TNIP-013) targets an SVM custody program, the custody program MUST enforce the following invariants. An implementation that fails any of them is non-conformant.

**(a) PDA ownership.** The custody program MUST own a PDA per user, derived as:

```
seeds = [b"oan-custody", owner_pubkey]
program_id = <custody program id>
```

The PDA is the sole signing authority over the user's wallet for the purposes of OAN-delegated activity. The user's token accounts and (where applicable) the user's R8004 mint freeze authority MUST be controlled by this PDA.

**(b) Mediated CPI.** Every outbound CPI executed on behalf of the user MUST be signed by the PDA via `invoke_signed`. The custody program MUST NOT expose any instruction path that allows a non-PDA signer to authorize a transfer or other consequential effect on the user's token accounts. Direct transfer instructions that bypass the custody program MUST be unreachable by construction (because the PDA is the account authority).

**(c) On-chain config check.** Before issuing `invoke_signed` for any outbound CPI, the custody program MUST validate the proposed inner instruction against on-chain config persisted on the user's custody PDA. The checks are:

| Check | Semantic |
|---|---|
| `per_tx_amount` | The instruction's effective transfer amount, denominated in the policy's `caps.unit` (TNIP-013 §4.1.1), MUST be ≤ the per-tx ceiling. |
| `daily_amount` (rolling) | The sum of effective transfer amounts within a 24-hour rolling window measured from `Clock::unix_timestamp` MUST be ≤ the daily ceiling. The custody program MUST persist windowed-spend state and update it atomically with `invoke_signed`. |
| `allowed_targets` | The inner instruction's target program ID MUST match the policy's target allowlist (CAIP-2-qualified). |
| `allowed_selectors` | The inner instruction's first-byte (or program-defined) discriminator MUST match the policy's selector allowlist for the target program. |
| `valid_after` / `valid_until` | The current `Clock::unix_timestamp` MUST lie in `[valid_after, valid_until]`. A zero `valid_until` MUST be interpreted as no upper bound. |
| Session key | When the instruction is authorized by a session key rather than the root key, the session key MUST be present in the active session-key set on the PDA, MUST not be expired, and MUST be subject to per-key per-call and cumulative-value ceilings. |

**(d) Guardian quorum for high-privilege operations.** Operations that alter the custody PDA's own config — rotating the root key, changing the guardian set, raising caps, extending validity, installing or revoking session keys, modifying the target or selector allowlists — MUST require a guardian-quorum signature. Guardians are an N-of-M set whose public keys are stored on the user's custody PDA. Quorum signatures MUST be composite Ed25519 + ML-DSA-65 matching the hybrid signature wire format defined in TNIP-012 §4.5; the custody program MUST verify both legs of each signing guardian's signature and MUST reject the operation if fewer than N valid quorum signatures are present.

**(e) Refusal of un-gated transfer instructions.** The custody program MUST reject any direct transfer-shaped instruction submitted to it that does not pass through the §4.4(c) check, even when the caller is the PDA itself. This rule defends against bugs in higher-level dispatch code that would otherwise allow a malformed proposal to reach `invoke_signed` without validation.

The custody program is the enforcement boundary. Off-chain pre-validation (§4.5) is supplementary.

### 4.5 Off-chain resolver (defense-in-depth)

Implementations MAY operate an off-chain `SpendingPolicyResolver` at the agent runtime, signing service, or middleware layer. The resolver MAY pre-validate proposed transactions before submission and MAY produce earlier and more actionable error messages than waiting for the custody program's rejection.

The resolver MUST NOT be the only enforcement layer. The following invariants apply:

- A relying party MUST NOT trust an agent's claim that an action was pre-validated. The custody program's `invoke_signed` is the evidence.
- If the off-chain resolver permits but the custody program rejects, the on-chain rejection wins. The agent MUST surface the on-chain error and MUST NOT retry by mutating the resolver to permit a wider call.
- If the off-chain resolver rejects but a counterfactual on-chain submission would have been approved, the agent MUST refuse-and-escalate per TNIP-013 §4.4 (HITL). The agent MUST NOT bypass the resolver to send the transaction.
- An agent runtime that lacks a custody program with the §4.4 invariants installed on the user's wallet MUST refuse to act on that wallet's behalf for delegated-agent or autonomous-agent classes, even if pre-validation passes.

The off-chain resolver and the on-chain custody program enforce the same `SpendingPolicy` record per TNIP-013 §4.1. The resolver's view MUST NOT be looser than the custody program's view.

### 4.6 OAN → SVM settlement binding

A settlement that took place on an SVM chain MUST be referenced from OAN-side records via the following object shape:

| Field | Type | Required | Description |
|---|---|---|---|
| `chain` | string (CAIP-2) | MUST | The SVM chain on which the settlement occurred (e.g., `solana:5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc`). |
| `tx_signature` | string | MUST | Base58-encoded transaction signature. The SVM runtime guarantees uniqueness within the chain. |
| `slot` | integer | MUST | The slot at which the transaction was confirmed. |
| `block_height` | integer | MUST | The block height at which the transaction was confirmed. Used together with `slot` for finality binding. |
| `amount` | string (decimal integer) | MUST | Settlement value in the smallest unit of `currency`. Decimal-string encoding avoids JavaScript number-precision loss. |
| `currency` | string (CAIP-19) | MUST | Asset identifier (e.g., `solana:5eykt4.../token:EPjFWdd5...USDC` for USDC). |

This is the SVM analog of the EVM settlement binding in TNIP-020 §4.6 and inherits TNIP-017's semantics for OAN-side settlement records. OAN-side dedup uses `(chain, tx_signature, slot)` as the composite key; the SVM runtime's signature-uniqueness rule prevents replay within a chain.

A receipt MUST be considered final when the validator quorum has voted to root the slot per the chain's finality rules. Relying parties that require stronger finality bounds MAY wait additional slots before treating the binding as final.

### 4.7 Guardian recovery

Updates to the custody PDA's config — root-key rotation, guardian-set changes, cap adjustments, validity extensions, allowlist edits — require a guardian-quorum signature per §4.4(d). The custody program MUST reject any config update that:

- Is signed only by the root key (or any single non-guardian key), and
- Would weaken policy (raise `per_tx_amount`, raise `daily_amount`, extend `valid_until`, add programs or selectors to allowlists, lower the guardian quorum threshold N, or shrink the guardian set M below N).

A config update that strictly tightens policy (lowers caps, narrows allowlists, shortens validity) MAY be permitted by the custody program without guardian quorum, at the implementation's discretion. The intent is that the root key can always make its own constraints stricter but never looser. Implementations that disallow even self-tightening without quorum are also conformant; this is a deployment choice.

A guardian recovery flow that rotates the root key MUST atomically install a fresh session-key set (revoking all prior session keys) so that a compromised session key cannot persist across recovery.

## 5. Wire format

Two records are defined: `SvmSettlementBinding` (the OAN-side reference to an SVM settlement, used inside TNIP-005 validation records and TNIP-017 settlement receipts) and `OanCustodyConfig` (an off-chain audit projection of the custody PDA's on-chain state, useful for auditors and relying parties that wish to inspect the policy without crawling the chain). Both records use JCS (RFC 8785) canonicalization for signing.

### 5.1 SvmSettlementBinding

```json
{
  "chain": "solana:5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc",
  "tx_signature": "5wHu1qwD6N8t...base58...",        /* SVM runtime signature, unique per chain */
  "slot": 273489201,
  "block_height": 251892044,
  "amount": "1250000",                                /* smallest unit; here 1.25 USDC */
  "currency": "solana:5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc/token:EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v"
}
```

### 5.2 OanCustodyConfig

```json
{
  "chain": "solana:5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc",
  "custody_pda": "8K9...base58...",                    /* PDA addressed by [b"oan-custody", owner_pubkey] */
  "owner_pubkey": "AaB...base58...",                   /* User's root pubkey */
  "policy_id": "01JFRC0K8X9VPMC0WJZ6KQ7XYZ",           /* TNIP-013 policy_id this PDA enforces */
  "subject_did": "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e",
  "caps": {
    "per_tx_amount": "50.00",
    "daily_amount": "500.00",
    "unit": "solana:5eykt4.../token:EPjFWdd5...USDC"
  },
  "valid_after": 1735689600,
  "valid_until": 0,                                    /* 0 = no upper bound */
  "allowed_targets": [                                 /* CAIP-2-qualified target program IDs */
    "solana:5eykt4.../program:TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
  ],
  "allowed_selectors": {                               /* keyed by target program ID; values are u8 discriminators */
    "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA": [3, 12]   /* SPL Token Transfer, TransferChecked */
  },
  "session_keys": [
    {
      "pubkey": "9zX...base58...",
      "valid_until": 1738281600,
      "per_call_cap": "5.00",
      "cumulative_cap": "50.00"
    }
  ],
  "guardians": {
    "threshold_n": 2,
    "members": [                                       /* hybrid pubkeys per TNIP-012 §4.5 (tag 0x02) */
      "did:tn:7e8a1c20-9b3d-4f2c-8a5e-7e8a1c209b3d#key-1",
      "did:tn:b3f29a01-...#key-1",
      "did:tn:e9c14d20-...#key-1"
    ]
  },
  "config_hash": "0x4a8b1c..."                         /* SHA-256 of JCS of the on-chain config snapshot */
}
```

The `config_hash` lets relying parties compare an off-chain audit projection against the canonical on-chain state. Mismatch indicates audit staleness; the on-chain state is authoritative.

## 6. Security considerations

**Off-chain bypass.** An agent runtime submits a transaction directly to the SVM RPC, bypassing the off-chain `SpendingPolicyResolver`. Mitigation: §4.4 makes the custody program the only path to a settled transfer; the user's token accounts are owned by the PDA, so any direct transfer attempt by the root key without going through the custody program either (a) is impossible because the root key is not the account authority, or (b) fails because the SVM runtime rejects a signature from a non-authority. The off-chain resolver is advisory.

**Custody-program upgrade authority.** A malicious upgrade authority deploys a new program version that omits the §4.4 checks. Mitigation: the custody program's upgrade authority MUST be (a) governed by guardian quorum, or (b) a verifiably immutable program (upgrade authority set to a burn address). Deployments SHOULD prefer immutable programs after a stability period. Relying parties MAY inspect the upgrade-authority status on-chain and refuse to trust mutable-authority custody for high-value operations.

**R8004 mirror staleness.** The on-chain mirror lags an OAN-substrate identity update (lifecycle change, KYC tier change, revocation). Mitigation: the canonical record per TNIP-012 §4.10 is the OAN-substrate `IdentityRecord`. Relying parties MUST resolve the canonical record on consequential operations and MUST treat the mirror as a discovery aid only. The cascade-bound time of 60 seconds in TNIP-012 §4.7 applies to the canonical record, not to chain mirrors.

**Soulbound bypass.** An attacker attempts a `Transfer` of an R8004 mint. Mitigation: the SPL Token-2022 `NonTransferable` extension is enforced by the runtime extension processor; the transfer instruction is rejected before any state change. Implementations MUST NOT issue R8004 mints without this extension.

**Replay.** An attacker rebroadcasts a signed SVM transaction. Mitigation: the SVM runtime's signature-uniqueness rule rejects duplicate `tx_signature` within a chain. OAN-side dedup uses `(chain, tx_signature, slot)` as the composite key; rebroadcast within the chain is impossible by construction, and rebroadcast across chains is prevented because `chain` is in the canonical preimage of the binding.

**CPI confusion / inner-instruction substitution.** A malicious caller crafts a proposed instruction whose outer shape passes the custody program's static check but whose inner-instruction target program is something other than what the policy permits. Mitigation: §4.4(c) requires the custody program to validate the inner instruction's target program ID against `allowed_targets` before `invoke_signed`. Implementations MUST validate the precise target program, not a wrapper, and MUST NOT trust client-supplied target metadata.

**Session-key compromise.** A session key is leaked. Mitigation: session keys are bounded by per-call and cumulative ceilings (§4.4(c), TNIP-013 §4.5); compromise within a session is capped, and a fresh guardian recovery (§4.7) atomically revokes all session keys. Long-lived autonomous agents SHOULD use `passkey_reattestation`, `guardian_reattestation`, or `tee_reattestation` per TNIP-013 §4.5 to bound session lifetime.

**Guardian quorum compromise.** An attacker compromises N-of-M guardian keys and lowers the threshold or weakens caps. Mitigation: this reduces to the standard quorum-compromise problem; guardians SHOULD use hybrid Ed25519 + ML-DSA-65 keys per TNIP-012 §4.5 and SHOULD distribute key material across distinct trust domains (e.g., one passkey-backed, one HSM-backed, one TEE-resident). The protocol does not mandate a recovery mechanism for total guardian compromise; the implementation's social-recovery design is the recourse.

**TLS termination.** R8004 metadata URIs and off-chain `OanCustodyConfig` audit projections retrieved over HTTP MUST be retrieved over TLS 1.3 or later.

## 7. Implementation notes

The custody program ID, the R8004 mirror program ID, and the per-chain CAIP-2 identifiers are deployment parameters and MUST be declared by the deployment, not by this spec. Mint rent costs, transaction fees, compute-unit budgets, and any operational economics are deployment concerns and are not normative.

The R8004 mirror MAY be issued by a guardian, by a custody program, or by a delegated issuer. The issuance flow is an operational concern; the only normative property is the resulting on-chain state (mint extensions and `TokenMetadata` fields per §4.2).

The custody program's on-chain config update path (§4.7) interacts with cache invalidation in any off-chain resolver. Implementations SHOULD subscribe to account-change notifications on the custody PDA so the off-chain resolver mirrors the on-chain state without TTL drift. Where subscription is unavailable, the resolver SHOULD re-read the PDA on every proposal.

The custody program is a small piece of code by design — its invariants are checkable by audit and its surface is bounded. Implementations are encouraged to publish the program's source, its build provenance, and the upgrade-authority status alongside the program ID so relying parties can independently verify §4.4 compliance.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- ChainAgnostic. *CAIP-2: Blockchain ID Specification.*
- ChainAgnostic. *CAIP-19: Asset Type and Asset ID Specification.*
- Solana. *SPL Token-2022 NonTransferable extension.*
- Solana. *SPL Token-2022 MetadataPointer extension.*
- Solana. *SPL Token-2022 TokenMetadata extension.*
- TNIP-012 OAN Identity.
- TNIP-013 OAN Delegation.
- TNIP-017 OAN Settlement (TNZO binding).

### 8.2 Informative

- Solana. *Cross-Program Invocation (CPI) documentation.*
- Anchor. *Anchor framework for Solana program development.*
- TNIP-001 OAN Resolver.
- TNIP-005 OAN Validation.
- TNIP-006 OAN Federation.
- TNIP-019 OAN Canton Profile.
- TNIP-020 OAN EVM Profile.
- OWASP. *Agentic Security Top 10.* 2026.
- NIST. *FIPS 204: Module-Lattice-Based Digital Signature Standard (ML-DSA).* 2024.
