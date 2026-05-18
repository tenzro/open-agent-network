# TNIP-020: OAN EVM Interop Binding

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft. Comments welcome via issues against `tenzro/open-agent-network`.

## 2. Abstract

OAN EVM Interop Binding specifies how OAN identity (TNIP-012), delegation (TNIP-013), and settlement (TNIP-017) records bind to EVM-compatible chains. The binding has two layers. The first is an OPTIONAL ERC-8004 Identity-Registry mirror that publishes `did:tn:` ↔ EOA / smart-account bindings for cross-chain discovery. The second is a NORMATIVE signer-side enforcement model: implementations that custody delegated-agent or autonomous-agent authority through an ERC-4337 smart account MUST enforce TNIP-013 spending policies via on-chain ERC-7579 validator modules. Off-chain pre-validation is defense-in-depth only; the on-chain validator module is the control of record. TNIP-020 is OPTIONAL as a whole, but where adopted the signer-side enforcement rule in §4.4 is MANDATORY.

## 3. Motivation

In May 2026 a category of agent-wallet drain incidents made the failure mode explicit. Autonomous agents whose "spending policy" lived in an off-chain TypeScript validation layer were drained by attackers who reached the signing key and submitted UserOperations through paths the off-chain validator never saw. The on-chain EntryPoint accepted every signature the smart account produced because no on-chain rule constrained it. The lesson, named as OWASP Agentic Top 10 risk #1 (Excessive Agency), is operational: policy enforced *outside* the signing path is not enforced.

EVM chains already provide the wire-level fix. ERC-7579 (Minimal Modular Smart Accounts) lets a smart account install validator modules that the ERC-4337 EntryPoint MUST consult before accepting any UserOperation. Moving TNIP-013 caps, allow-lists, and recovery rules into ERC-7579 modules puts enforcement on the signing path itself, where neither the agent's own code nor an attacker who reaches the signing key can bypass it.

TNIP-020 pins this enforcement model so all OAN-compliant EVM custody — passkey-wallets, MPC-wallets, hardware-wallets, TEE-resident signers — shares one auditable surface. The optional ERC-8004 mirror serves a separate purpose: cross-chain discovery, so a relying party encountering a smart-account address on an EVM chain can find its OAN `did:tn:` identity without an out-of-band lookup.

## 4. Specification

### 4.1 CAIP identifiers

EVM chains are identified per CAIP-2 as `eip155:<chain_id>`. TNIP-020 does NOT enumerate which EVM chains are conformant; implementations declare the chains they support in their AgentCard `payments[].chains` (per TNIP-001 §4.2a) and in their TNIP-013 `allowed_chains` (per TNIP-013 §4.1).

Tokens on EVM chains are identified per CAIP-19 as `eip155:<chain_id>/erc20:<address>` for ERC-20 assets and `eip155:<chain_id>/slip44:60` for the native chain asset. All wire records that carry chain or asset identifiers MUST use CAIP-2 / CAIP-19 forms.

### 4.2 Identity mirror (OPTIONAL)

An implementation MAY publish a `did:tn:` ↔ EVM address binding on-chain. When it does so, the implementation SHOULD use an ERC-8004 Identity Registry contract for that publication. TNIP-020 does NOT pin a specific registry contract address; the deployed address is an implementation manifest parameter declared per chain.

The mirror MUST observe the following normative invariants:

| Invariant | Requirement |
|---|---|
| Agent identifier derivation | `agentId = keccak256(utf8(did_string))` — byte-identical to ERC-8004 `register`. |
| Value | The mirror entry's value MUST be the CID of the AgentCard for that DID (per TNIP-001 §4.5). |
| Authority | The mirror MAY be written by any party that controls the EVM address; the mirror itself is not the source of trust. |
| Canonical record | The OAN-substrate `IdentityRecord` (per TNIP-012) is authoritative. When the mirror and the canonical record disagree, the canonical record wins and the mirror MUST be refused. |

A relying party MAY use the mirror as a discovery hint to find a `did:tn:` from an EVM address it encounters in the wild. A relying party MUST NOT rely on the mirror as the sole evidence of identity binding; the `IdentityRecord` resolved via TNIP-001 is the canonical source.

### 4.3 Soulbound semantics

When the ERC-8004 mirror in §4.2 is published as an ERC-721 token, the token MUST be soulbound. Concretely, `transferFrom(address,address,uint256)` and `safeTransferFrom(address,address,uint256[,bytes])` MUST revert. Identity is bound to the controller key / smart account, not to the NFT collector. A mirror implementation whose identity tokens are transferable is non-conformant.

Burn semantics are implementation-defined; the mirror MAY support a guardian-authorized burn for revoked identities, but burn MUST NOT be used as a substitute for the TNIP-012 §4.6 revocation lifecycle. The canonical record is what relying parties consult.

### 4.4 Signer-side enforcement (NORMATIVE)

This section is the load-bearing claim of TNIP-020. When OAN delegation (TNIP-013) targets a smart account on an EVM chain, the smart account MUST install all three ERC-7579 validator modules listed below, and the ERC-4337 EntryPoint MUST AND-combine their verdicts before accepting any UserOperation. This is the on-chain twin of the TNIP-013 §4.2 normative requirement that policy enforcement live on the signing path.

| Module role | Function | TNIP binding |
|---|---|---|
| SocialRecoveryValidator | N-of-M guardian quorum with composite Ed25519 + ML-DSA-65 signatures (per TNIP-012 §4.5). Required for any post-recovery validator-module change. | TNIP-012 §4.6 recovery; TNIP-013 §4.9 lifecycle. |
| SessionKeyValidator | Session-bound key with `allowed_targets`, `allowed_selectors`, `value_per_call`, cumulative `value_total`, `valid_after`, `valid_until`. | TNIP-013 §4.1.2 selectors; §4.5 session rotation. |
| SpendingLimitValidator | On-chain twin of TNIP-013 `SpendingPolicy.caps`. Enforces `per_tx_amount`, `daily_amount`, `monthly_amount` against the unit declared in `caps.unit`. | TNIP-013 §4.1.1 caps. |

The standard ERC-7579 module-management selectors are normative. They are byte-identical across the Safe, Biconomy Nexus, ZeroDev Kernel, and Rhinestone ecosystems, and conformant TNIP-020 smart accounts MUST expose them at the same selectors:

| Selector | Function |
|---|---|
| `0x9517e29f` | `installModule(uint256, address, bytes)` |
| `0xa71763a8` | `uninstallModule(uint256, address, bytes)` |
| `0x112d3a7d` | `isModuleInstalled(uint256, address, bytes)` |
| `0xa97bfdd1` | `validateUserOp(PackedUserOperation, bytes32)` |

The EntryPoint MUST call `validateUserOp` against every installed module and MUST treat the verdict as AND-conjunctive: every installed module MUST approve. Combined `validAfter = max(per-module validAfter)`; combined `validUntil = min over nonzero(per-module validUntil)`. A UserOperation rejected by any one module MUST be rejected by the EntryPoint as a whole.

A smart account that custodies delegated-agent or autonomous-agent authority and does NOT have all three modules installed is non-conformant with TNIP-020. A relying party that observes a TNIP-013 `SpendingPolicy` whose `validator_module_refs` entry for an EVM chain resolves to a smart account missing any of the three modules MUST refuse settlements from that account on that chain.

### 4.5 Off-chain resolver (defense-in-depth)

Implementations MAY operate an off-chain spending-policy resolver — caps tracking, allow-list checks, rolling-window state — at the agent runtime, in payment middleware, or in an MPC signing service. The off-chain resolver produces earlier failures, better error messages, and avoids wasting gas on rejected UserOperations.

The off-chain resolver MUST NOT be the only enforcement layer. The following rules govern its interaction with the §4.4 modules:

- If the off-chain resolver permits a UserOperation but an on-chain validator module rejects it, the on-chain rejection wins. The EntryPoint refuses the UserOperation regardless of off-chain state.
- If the off-chain resolver rejects a UserOperation but the on-chain validator modules would have approved it, the UserOperation MUST be REFUSED at the signer (refuse-and-escalate, per TNIP-013 §4.3). The agent runtime MUST NOT be looser than the on-chain policy and MAY be stricter.
- The off-chain resolver's verdict is NOT carried on-chain. A relying party MUST NOT trust the agent's claim that an off-chain resolver approved an action; the on-chain validator module's verdict is the evidence.

This is the wire reflection of the May-2026 incident lesson: off-chain policy that the signer can route around is not policy.

### 4.6 OAN → EVM settlement binding

Settlements that originate from an OAN-bound delegation but execute on an EVM chain are recorded as an `EvmSettlementBinding` wire record, mirrored from TNIP-017 §4.6. Top-level fields:

| Field | Type | Required | Description |
|---|---|---|---|
| `chain` | string (CAIP-2) | MUST | `eip155:<chain_id>` of the execution chain. |
| `tx_hash` | string | MUST | `0x`-prefixed 32-byte hash of the settled transaction. |
| `block_height` | integer | MUST | Block height in which the transaction was included. |
| `log_index` | integer | MUST | Log index of the canonical settlement event within the transaction's receipt. |
| `amount` | string | MUST | Smallest-unit integer string (e.g., wei for native, smallest unit for ERC-20). Decimal points are non-conformant. |
| `currency` | string (CAIP-19) | MUST | Asset identifier per §4.1. |
| `policy_id` | string | MAY | TNIP-013 `policy_id` under which the action was authorized. |
| `validator_install_proof` | string | MAY | TNIP-013 `validator_module_refs[].install_proof` for the chain of execution. |

A relying party that demands TNIP-005 validation evidence MUST verify that `tx_hash` was produced by a smart account whose §4.4 validator modules are installed at `block_height`.

### 4.7 Validator module install / uninstall

`installModule` and `uninstallModule` calls on a TNIP-020 smart account are themselves UserOperations and MUST be validated by the currently-installed module set. Specifically:

- Pre-recovery, when only the root key is in control, the root key MAY install validator modules (initial setup is the first signed transaction). The smart account configuration MUST require all three §4.4 modules to be installed at construction; an unconfigured smart account MUST NOT be advertised as a TNIP-020 custody account.
- Post-recovery, `installModule` and `uninstallModule` MUST require a SocialRecoveryValidator guardian-quorum proof. This is the on-chain defense against an attacker who has captured the root key: the attacker cannot uninstall the SpendingLimitValidator without first satisfying the guardian quorum.
- `uninstallModule` of any of the three §4.4 modules MUST always require a guardian-quorum proof, regardless of recovery state. Defense against the May-2026 drain pattern depends on this invariant.

A smart account whose configuration permits root-key-only uninstall of any §4.4 module is non-conformant with TNIP-020.

## 5. Wire format

The `EvmSettlementBinding` and `Erc7579ModuleSet` JSON Schemas are at:

- `spec/wire/evm-settlement-binding.schema.json`
- `spec/wire/erc7579-module-set.schema.json`

The schemas are normative; this section is illustrative. JCS (RFC 8785) is the canonical serialization for signing per TNIP-012 §4.2.

```json
{
  /* EvmSettlementBinding */
  "chain": "eip155:8453",
  "tx_hash": "0x7f0bd0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9",
  "block_height": 18420000,
  "log_index": 42,
  "amount": "50000000",
  "currency": "eip155:8453/erc20:0x833589fcd6edb6e08f4c7c32d4f71b54bda02913",
  "policy_id": "01JFRC0K8X9VPMC0WJZ6KQ7XYZ",
  "validator_install_proof": "0x9c1ab2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1"
}
```

```json
{
  /* Erc7579ModuleSet — off-chain audit shape published alongside the AgentCard */
  "smart_account": "eip155:8453:0xa1b2c3d4e5f60718293a4b5c6d7e8f9a0b1c2d3e",
  "modules": [
    {
      "role": "social_recovery",
      "address": "0x000000000000000000000000000000000000101d",
      "config_hash": "z6Mk...config-hash",
      "install_block": 18419800
    },
    {
      "role": "session_key",
      "address": "0x000000000000000000000000000000000000101e",
      "config_hash": "z6Mk...config-hash",
      "install_block": 18419801
    },
    {
      "role": "spending_limit",
      "address": "0x000000000000000000000000000000000000101f",
      "config_hash": "z6Mk...config-hash",
      "install_block": 18419802
    }
  ],
  "entry_point_version": "0.8.0"
}
```

The module addresses shown are illustrative; per §4.4 the modules' roles and the management selectors are normative, the deployment addresses are implementation manifest parameters.

## 6. Security considerations

**Signer-only-key compromise.** An attacker captures the root signing key of a TNIP-020 smart account. Mitigation: the SocialRecoveryValidator module per §4.4 requires guardian quorum to install or uninstall validator modules. The attacker cannot remove the SpendingLimitValidator without first compromising the guardian quorum, so the spending ceilings hold even against full root-key compromise.

**Session-key over-scope.** A long-lived session key is granted broader authority than the policy permits. Mitigation: the SessionKeyValidator module per §4.4 enforces `allowed_targets`, `allowed_selectors`, per-call value caps, cumulative value caps, and `valid_after` / `valid_until` windows on every UserOperation. Session rotation per TNIP-013 §4.5 bounds the blast radius of a session-key leak.

**The drain pattern (May-2026 incidents).** An attacker reaches the signing path through a route the off-chain validator does not see, then drains the wallet at full root authority. Mitigation: the EntryPoint's AND-combined verdict per §4.4 means every UserOperation passes through the SpendingLimitValidator on-chain, regardless of how it reached the signer. The off-chain resolver per §4.5 is explicitly demoted to advisory; the on-chain module is the control of record.

**Off-chain bypass attack.** An implementation operates an off-chain resolver and treats it as primary, leaving the on-chain modules misconfigured or absent. Mitigation: TNIP-020 §4.5 makes the off-chain resolver advisory by spec. A relying party MUST refuse to settle from a smart account whose §4.4 modules are not installed; the wire policy's `validator_module_refs` and the relying party's verification per TNIP-013 §4.2.1 catch the misconfiguration before any value moves.

**Soulbound bypass.** An adversary attempts to transfer an ERC-8004 mirror identity NFT. Mitigation: §4.3 requires both `transferFrom` and `safeTransferFrom` to revert. An identity-mirror implementation that permits transfer is non-conformant and MUST be refused by relying parties as a source of identity binding.

**ERC-8004 mirror staleness.** The on-chain mirror lags the canonical OAN-substrate `IdentityRecord`. Mitigation: §4.2 makes the canonical record authoritative. Relying parties that consult the mirror MUST treat a discrepancy as evidence of mirror lag and resolve the canonical record via TNIP-001 before transacting. The mirror is a discovery aid, not a source of truth.

**Mirror takeover.** An adversary publishes a mirror entry binding a `did:tn:` they do not control to an address they do control. Mitigation: §4.2 specifies that the mirror is not the source of trust. A relying party MUST verify that the address in the mirror entry is also present in the canonical `IdentityRecord` `verification_methods` (or in an EVM-binding section of the AgentCard); a mismatch is non-conformant evidence and the mirror entry MUST be refused.

**Validator-module substitution.** An attacker installs a different module at the same role and tricks a relying party into accepting it. Mitigation: `validator_module_refs` in TNIP-013 §4.1.3 binds the wire policy to the specific `validator_address`; the relying party's `install_proof` verification reads the on-chain module map and refuses any address that does not match. The `Erc7579ModuleSet` audit record in §5 binds the module's `config_hash` so configuration drift is detectable.

**TLS termination.** `EvmSettlementBinding` and `Erc7579ModuleSet` records transported over HTTP MUST be retrieved over TLS 1.3 or later. RPC endpoints consulted for `install_proof` verification MUST use TLS 1.3 or run over a secured transport (e.g., a libp2p secure channel).

## 7. Implementation notes

ERC-8004 Identity Registry contract addresses are per-chain deployment parameters declared in implementation manifests, not protocol-pinned. TNIP-020 does not enumerate supported EVM chains, fee currencies, mint fees, or gas budgets; those are operational choices that vary by implementation and chain. The ERC-4337 EntryPoint version against which a smart account validates UserOperations is implementation-defined; the §4.4 selectors are byte-identical across the EntryPoint v0.7 and v0.8 ecosystems.

A minimum-viable TNIP-020 custody implementation is approximately:

- A smart-account factory that constructs accounts with all three §4.4 modules installed at construction.
- A SocialRecoveryValidator, SessionKeyValidator, and SpendingLimitValidator module set (existing implementations from Safe, Biconomy Nexus, ZeroDev Kernel, or Rhinestone all expose conforming module interfaces).
- A wire-policy resolver that reads TNIP-013 `validator_module_refs[].install_proof` and verifies it against the chain's canonical state.
- An OPTIONAL ERC-8004 Identity Registry adapter for `did:tn:` ↔ smart-account discovery, observing the §4.3 soulbound semantics.
- An OPTIONAL off-chain pre-validator that mirrors the SpendingLimitValidator's caps, observing the §4.5 advisory-only rule.

For relying parties, the verification path is: (a) resolve the AgentCard per TNIP-001 to find the policy; (b) resolve the TNIP-013 `SpendingPolicy` and locate the `validator_module_refs` entry for the chain of execution; (c) read the on-chain module map at the smart account's address and verify the modules from §4.4 are installed; (d) accept the settlement only if all three modules are present and the `install_proof` matches.

Implementations are encouraged to expose an `Erc7579ModuleSet` retrieval interface at `/.well-known/tn/erc7579-module-set/<chain>/<address>` to make audit by third parties straightforward without per-relying-party chain RPC access.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs to Indicate Requirement Levels.*
- IETF. *RFC 8785: JSON Canonicalization Scheme (JCS).* 2020.
- IETF. *RFC 8446: The Transport Layer Security (TLS) Protocol Version 1.3.* 2018.
- CAIP. *CAIP-2: Blockchain ID Specification.*
- CAIP. *CAIP-19: Asset Type and Asset ID Specification.*
- Ethereum. *ERC-4337: Account Abstraction Using Alt Mempool, v0.8.*
- Ethereum. *ERC-7579: Minimal Modular Smart Accounts.*
- TNIP-012 OAN Identity.
- TNIP-013 OAN Delegation.
- TNIP-017 OAN Settlement (TNZO binding).

### 8.2 Informative

- Ethereum. *ERC-8004: Trustless Agents.* Mainnet 2026-01-29.
- Ethereum. *ERC-1271: Standard Signature Validation Method for Contracts.*
- Ethereum. *ERC-6900: Modular Smart Contract Accounts and Plugins.*
- OWASP. *Agentic Security Top 10.* 2026.
- Safe. *Safe Modular Smart Account architecture.*
- Biconomy. *Nexus Modular Smart Account.*
- ZeroDev. *Kernel Smart Account.*
- Rhinestone. *Module Ecosystem.*
- TNIP-001 OAN Resolver.
- TNIP-005 OAN Validation.
- TNIP-019 OAN Canton Profile.
- TNIP-021 OAN Solana Profile.
- NIST. *FIPS 204: Module-Lattice-Based Digital Signature Standard (ML-DSA).* 2024.
