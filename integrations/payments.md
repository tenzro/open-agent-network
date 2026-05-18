# OAN Integration: Payment Protocols

**Status:** Informational.

## 1. Why payments

OAN is settlement-aware: AgentCards declare payment endpoints (TNIP-001), Mesh receipts reference payment proofs (TNIP-003), and ValidationRecords carry settlement legs (TNIP-005). OAN does not invent a payment protocol; it composes with existing ones.

The recognized payment protocols in 2026 are:

- **AP2** (Agent Payments Protocol). Stripe-led, intent and cart mandates with shared payment tokens.
- **x402** (Coinbase). HTTP 402 stateless one-shot payments, USDC-native via EIP-3009.
- **MPP** (Machine Payments Protocol). Stripe + Tempo. Session-based streaming with HTTP 402 challenges.
- **ACP** (Agent Commerce Protocol). Shared payment token primitive.
- **Direct on-chain transfers** on settlement chains (TNZO, ETH, USDC).

## 2. AgentCard payment endpoints

An AgentCard's `payments[]` field declares the protocols and endpoints the agent supports. Each entry:

```json
{
  "protocol": "ap2" | "x402" | "mpp" | "acp" | "direct",
  "endpoint": "https://...",
  "currency": "tnzo:1e-18" | "usdc:1e-6" | "eth:1e-18" | ...,
  "metadata": { ... }
}
```

A client choosing a payment protocol picks one of the agent's declared endpoints based on its own protocol support and currency preferences.

## 3. Per-protocol mapping

### 3.1 AP2 (Agent Payments Protocol)

AP2 has three mandate types: IntentMandate, CartMandate, PaymentMandate. The OAN touch points:

- An OAN AgentCard's `payments[]` for AP2 carries the AP2 issuer URL and supported mandate types.
- A Mesh AttestationRequest's `payment_proof` for AP2 references the CartMandate hash that authorized the storage payment.
- A ValidationRecord's `settlement` field for AP2 references the CartMandate hash + settlement chain transaction.

AP2 mandate validation per the AP2 specification — Tenzro provides a reference validator at `tenzro_validateMandatePair` RPC.

### 3.2 x402 (Coinbase)

x402 is HTTP 402-based, stateless, EIP-3009-encoded. The OAN touch points:

- AgentCard's `payments[]` for x402 carries the x402 facilitator URL.
- A Mesh AttestationRequest's `payment_proof` for x402 references the EIP-3009 `transferWithAuthorization` transaction hash.
- A ValidationRecord's `settlement` field for x402 references the same.

### 3.3 MPP (Machine Payments Protocol)

MPP is session-based, HTTP 402 challenges, with a session manager tracking per-token billing. The OAN touch points:

- AgentCard's `payments[]` for MPP carries the MPP session-server URL.
- A Mesh AttestationRequest's `payment_proof` for MPP references the MPP session ID + receipt hash.
- A ValidationRecord's `settlement` field for MPP references the same.

### 3.4 ACP (Agent Commerce Protocol)

ACP defines a shared payment token primitive. The OAN touch points:

- AgentCard's `payments[]` for ACP carries the ACP token-issuer URL.
- A Mesh AttestationRequest's `payment_proof` for ACP references the ACP token's reference.
- A ValidationRecord's `settlement` field for ACP references the same.

### 3.5 Direct on-chain transfer

For agents accepting direct on-chain payments, the AgentCard's `payments[]` for `direct` carries:

- The chain ID (CAIP-2 — e.g., `eip155:1` for Ethereum mainnet, `eip155:8453` for Base).
- The receiving address.
- The currency unit (CAIP-19 asset ID where applicable, e.g., `eip155:1/erc20:0xa0b86a33...`).

A Mesh AttestationRequest's `payment_proof` for direct references a chain transaction hash (CAIP-19/CAIP-122 form RECOMMENDED). A ValidationRecord's `settlement` field for direct references the same.

### 3.6 Smart-account and authorization standards (Ethereum ecosystem)

For agents settling on EVM chains, several ERCs underlie the practical settlement primitives a payment protocol may compose with. These are not OAN-specific but are catalogued here so implementations align on them:

| ERC | Title | Use in OAN |
|---|---|---|
| ERC-3009 | Transfer With Authorization | Underpins x402 (off-chain authorization, on-chain settlement). |
| ERC-2612 | Permit (EIP-712 signed approvals) | Permits gasless allowances; AP2 cart-mandate flows MAY rely on this. |
| ERC-7702 | EOA → smart-contract account temporary delegation | Lets EOAs act as smart accounts for a single transaction; agent-driven settlement composes cleanly. |
| ERC-4337 | Account Abstraction via EntryPoint | Smart-account agents ("agents that hold their own keys") use 4337 bundlers and paymasters. |
| ERC-7715 | Request Permissions From Wallets | Standard handshake for an agent to request scoped permissions from a user wallet — composes with TNIP-011 UCAN delegations. |
| ERC-7821 | Minimal Batch Executor Interface | Batched call execution for smart-account agents. |

OAN does not require any specific ERC; an implementation chooses based on the chain and wallet ecosystem it targets. This addresses `gap-analysis-2026-05` M11.

### 3.7 HTTP message signatures (RFC 9421)

Where payment endpoints exchange HTTP requests (x402, MPP, AP2 facilitator calls), implementations SHOULD sign requests using HTTP Message Signatures (RFC 9421) with the agent's TNIP-001 verification key. This binds the on-the-wire request to the agent's DID and complements (rather than replaces) protocol-specific signatures over payment proofs.

## 4. Settlement leg in ValidationRecord

Per TNIP-005 §4.7, every ValidationRecord MUST carry a settlement leg referencing one of the OAN-recognized payment protocols. The settlement leg is structured per-protocol; OAN does not specify a single settlement-leg format because the protocols differ.

A reference settlement-leg JSON structure:

```json
{
  "protocol": "ap2",
  "reference": {
    "cart_mandate_hash": "...",
    "chain_id": "eip155:1",
    "transaction_hash": "0x..."
  },
  "amount": { "unit": "usdc:1e-6", "amount": "1000000" }
}
```

The verifier checking a ValidationRecord settlement leg defers to the underlying payment protocol's verification rules.

## 5. Adoption path

For a new payment protocol to be OAN-recognized:

1. The protocol specification MUST be public and stable.
2. A reference verifier for the protocol's payment proof MUST be available.
3. An entry in this document describing the OAN touch points (AgentCard, AttestationRequest, ValidationRecord) MUST be added.

OAN does not pick a winner among payment protocols. Adding a new protocol is editorial.

## 6. References

- AP2: Agent Payments Protocol.
- x402: Coinbase HTTP 402 Payment Protocol.
- MPP: Machine Payments Protocol (Stripe + Tempo).
- ACP: Agent Commerce Protocol.
- CAIP-2: Blockchain ID Specification.
- CAIP-19: Asset Type and Asset ID Specification.
- CAIP-122: Sign-In With X.
- ERC-3009: Transfer With Authorization.
- ERC-2612: Permit Extension for ERC-20.
- ERC-7702: Set EOA account code.
- ERC-4337: Account Abstraction Using Alt Mempool.
- ERC-7715: Request Permissions From Wallets.
- ERC-7821: Minimal Batch Executor Interface.
- IETF. *RFC 9421: HTTP Message Signatures.*
- TNIP-001 OAN Resolver.
- TNIP-003 OAN Mesh.
- TNIP-005 OAN Validation.
- TNIP-011 OAN Auth (Delegated Authority).
