# TNIP-005: OAN Validation

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Validation specifies a verification record format and a four-mode verification framework for agent work. A `ValidationRecord` carries the DID of the agent that did the work, the DID of the requester, the work hash, the validation mode (TEE-attested / ZK-proven / optimistic / restaked), the validator's attestation, and a settlement leg. The spec does not pick a winner among the four modes; different work products warrant different modes. Validators MAY use any TEE provider, any ZK system, any optimistic dispute protocol, or any restaked operator network whose evidence format is documented. ValidationRecords are first-class on Discover (TNIP-004) and may bind MeshReceipts (TNIP-003) and skill executions (TNIP-002).

## 3. Motivation

When an agent does work, how does anyone know the work was done correctly? The default answer today is "trust the operator." For an agent web that is permissionless, payable, and federated, "trust the operator" is insufficient.

Multiple verification primitives exist. Hardware-attested TEEs (Intel TDX, AMD SEV-SNP, AWS Nitro, NVIDIA confidential computing). Zero-knowledge systems (EZKL for inference, Risc Zero for general computation, Plonky3 for native AIRs, Lagrange DeepProve, Cysic). Optimistic verification (Arbitrum BoLD model, with challenge windows). Restaked verification (EigenLayer AVS, EigenAI, EigenCompute). ERC-8004's Validation Registry on Ethereum mainnet (live 2026-01-29) provides an on-chain coordination point.

What is missing is a single specification that defines the record format these primitives produce, the verification interface a client uses, and the dispute resolution mechanism. OAN Validation provides that.

## 4. Specification

### 4.1 The four verification modes

| Mode | Trust assumption | Latency | Cost |
|---|---|---|---|
| `tee-attested` | Hardware TEE vendor + attestation chain | Low (ms) | Low |
| `zk-proven` | Soundness of ZK system | Medium (s–min for proving; ms for verification) | Variable |
| `optimistic` | At least one honest watcher within challenge window | High (challenge window, hours–days) | Lowest |
| `restaked` | At least 2/3 of restaked operators honest | Low (consensus rounds) | Medium |

A ValidationRecord MUST declare its mode. A verifier MUST run mode-appropriate verification.

### 4.2 The ValidationRecord

| Field | Required | Description |
|---|---|---|
| `record_id` | MUST | Globally unique. RECOMMENDED: SHA-256 over canonical content. |
| `agent_did` | MUST | Agent that did the work. |
| `requester_did` | MUST | Requester (may equal agent_did for self-attestation). |
| `work_hash` | MUST | Hash of the work product (output of the agent). |
| `work_kind` | MUST | One of: `inference`, `settlement`, `skill_execution`, `mesh_storage`, `cross_chain_message`, `custom`. |
| `transport_refs` | MUST | References to the MCP/A2A messages that requested and produced the work. |
| `mode` | MUST | One of `tee-attested`, `zk-proven`, `optimistic`, `restaked`. |
| `evidence` | MUST | Mode-specific evidence (see §4.3–§4.6). |
| `settlement` | MUST | Reference to the payment that settled this work (per TNIP-001 AgentCard payment endpoints). |
| `mesh_receipts` | MAY | References to MeshReceipts (TNIP-003) attesting durable storage of work product. |
| `validator_did` | MUST | Validator's DID. |
| `validator_signature` | MUST | Detached signature by validator. |
| `issued_at` | MUST | ISO 8601 UTC. |

### 4.3 Mode: `tee-attested`

The `evidence` object carries:

| Sub-field | Required | Description |
|---|---|---|
| `tee_provider` | MUST | One of `intel-tdx`, `amd-sev-snp`, `aws-nitro`, `nvidia-cc`, or a registered alternative. |
| `attestation` | MUST | Vendor-specific attestation document (TDREPORT+Quote for TDX, SNP_GET_REPORT for SEV-SNP, COSE_Sign1 NSM doc for Nitro, NRAS JWT for NVIDIA). |
| `attestation_signature_chain` | MUST | X.509 chain to the vendor's pinned root CA. |
| `enclave_measurement` | MUST | MRENCLAVE (TDX), MEASUREMENT (SEV-SNP), or equivalent. |
| `binding` | MUST | Cryptographic binding from the attestation to the work hash and transport refs. |

A verifier MUST verify the X.509 chain to the pinned vendor root, MUST verify the attestation signature, and MUST verify the binding. Failure of any step invalidates the record.

### 4.4 Mode: `zk-proven`

The `evidence` object carries:

| Sub-field | Required | Description |
|---|---|---|
| `proof_system` | MUST | One of `plonky3-koalabear`, `risc0`, `ezkl`, `noir`, `sp1`, `gnark`, or a registered alternative. |
| `circuit_id` | MUST | Identifier of the AIR / circuit. |
| `proof_bytes` | MUST | Serialized proof. |
| `public_inputs` | MUST | Public inputs as binary chunks. |
| `verifying_key_id` | MUST | Identifier of the verifying key (or a content hash thereof for transparent setups). |

A verifier MUST run the proof system's verifier against the public inputs and the verifying key. The verifier MUST compute the canonical commitment `commitment = SHA-256(circuit_id ‖ proof_bytes ‖ Σ(len_le(pi) ‖ pi))` and MAY record it on a settlement-layer commitment registry as an O(1) on-chain check.

### 4.5 Mode: `optimistic`

The `evidence` object carries:

| Sub-field | Required | Description |
|---|---|---|
| `dispute_window_seconds` | MUST | Length of the challenge window. |
| `posted_at` | MUST | When the work was posted. |
| `challenge_endpoint` | MUST | Where a challenger may submit a challenge. |
| `bond_amount` | MUST | Bond posted by the asserter. |
| `arbitration_chain` | MUST | The chain on which dispute is resolved. |
| `arbitration_protocol` | MUST | Protocol identifier (e.g., `bold-v1`, `tenzro-dispute-v1`). |

A ValidationRecord in `optimistic` mode is provisional until `dispute_window_seconds` elapses without a successful challenge. Verifiers MUST treat such records as not-yet-final.

### 4.6 Mode: `restaked`

The `evidence` object carries:

| Sub-field | Required | Description |
|---|---|---|
| `operator_set` | MUST | Identifier for the operator set (e.g., `eigenlayer:avs:0x...`). |
| `quorum_signatures` | MUST | Aggregate signature from the operator set (BLS preferred). |
| `quorum_threshold` | MUST | The threshold met (e.g., `2/3`). |
| `slashing_conditions` | MUST | Reference to the operator-set's slashing rules. |

A verifier MUST verify the aggregate signature against the operator set's published keys and MUST verify the quorum threshold was met.

### 4.7 Settlement leg

Every ValidationRecord MUST carry a settlement leg referencing one of the OAN-recognized payment protocols. The settlement leg may be:

- An AP2 cart-mandate hash + chain reference.
- An x402 settlement transaction reference.
- An MPP receipt hash + session ID.
- An ACP shared-payment-token reference.
- A direct on-chain transfer hash on a settlement chain.

The `settlement.chain` field, when present, MUST be a CAIP-2 chain identifier (e.g., `eip155:1` for Ethereum mainnet) per CAIP-2. The `settlement.tx` field, when present, SHOULD be a CAIP-19 or CAIP-122-compatible transaction reference for cross-chain interoperability.

A ValidationRecord without a settlement leg is acceptable only if the work was performed for free and the agent's pricing schedule explicitly permits this; the spec recommends including a settlement leg even for zero-amount transactions for auditability.

### 4.7a Inference evidence (model-bound work)

When `work_kind=inference`, the record MUST carry an `inference_evidence` block:

| Sub-field | Required | Description |
|---|---|---|
| `model_id` | MUST | Identifier of the model used (e.g., a model-card DID, or `provider_did/model_name@version`). |
| `model_hash` | MUST | Content-addressed hash of the model weights or, for proprietary models, of the model card. |
| `prompt_hash` | MUST | Hash of the canonicalized prompt + system instructions. |
| `output_hash` | MUST | Hash of the produced output. |
| `tokens_in` | MAY | Input token count, for billing reconciliation. |
| `tokens_out` | MAY | Output token count. |
| `kv_cache_root` | MAY | Merkle root over KV-cache state, for resumable / multi-turn evidence. |
| `provider_did` | MAY | DID of the TNIP-008 provider that ran the inference. |

The inference evidence binds an inference output to a specific model + prompt and is verifiable by replay (for deterministic decoding) or by ZK / TEE attestation (for any decoding).

### 4.7b C2PA Content Credentials

A ValidationRecord MAY carry a `c2pa_manifest_uri` referencing a C2PA Content Credentials manifest (per the C2PA 2.x technical specification) describing the provenance and edit history of the work product. This is RECOMMENDED for outputs that are media artifacts (images, audio, video, documents) consumed by humans downstream.

The C2PA manifest MUST be content-addressed (typically a Mesh CID) and the manifest's signature MUST chain to a public trust list. Verifiers SHOULD validate the C2PA manifest where present and SHOULD surface its assertions to end-users.

This addresses `gap-analysis-2026-05` M7 (provenance for AI-generated content).

### 4.8 Where ValidationRecords live

A ValidationRecord MAY be:

- Persisted on a Validation Registry contract on a public chain (e.g., ERC-8004 Validation Registry on Ethereum mainnet).
- Recorded on Tenzro, as a proof attestation that its `ZK_VERIFY` precompile answers, or in the ERC-8004 Validation Registry contract deployed at its genesis.
- Persisted in OAN Mesh as a content-addressed blob.
- Federated across registries via TNIP-006.

The spec does not mandate a single storage location; multiple parallel locations are explicitly permitted.

### 4.8a Relying-party obligations (normative)

A "relying party" is any entity that consumes the output of an agent and bears downstream consequences for acting on it (executing a settlement, persisting state, forwarding the output to a third party, presenting the output to a human as authoritative).

A relying party MUST classify the operation as **consequential** or **non-consequential**:

- **Consequential** operations include, but are not limited to: any settlement leg in any payment protocol; any state change persisted past the current session; any output presented as authoritative to a human (medical advice, legal advice, financial advice, autonomous action authorization); any output forwarded to a third party that itself acts on it; any output crossing a regulated boundary (EU AI Act high-risk-system classification, HIPAA, financial advisory).
- **Non-consequential** operations include: ephemeral conversational turns with no downstream effect; suggestion-only outputs presented with explicit "draft" framing where the human takes independent action; throwaway computation whose output is discarded.

For consequential operations, the relying party MUST demand a ValidationRecord and MUST refuse to act on the agent's output if a record is not produced. The relying party MUST verify the record per the mode-appropriate rules in §4.3–§4.6 and MUST verify the settlement leg per §4.7. A relying party that acts on consequential output without a ValidationRecord is non-conformant.

For non-consequential operations, the relying party SHOULD demand a ValidationRecord where the cost permits it. The relying party MUST disclose to its caller whether it verified the output.

The classification of an operation is the relying party's responsibility; an agent's self-classification is advisory and MAY be overridden upward (toward consequential) but MUST NOT be overridden downward by the relying party.

This addresses claim 5 of the OAN framing (enforceability vs policy-as-PDF): a ValidationRecord that exists but is never demanded provides no safety property. Relying-party MUST-demand makes the property unforgeable at the consumption step.

### 4.9 Vendor neutrality (normative)

The spec MUST accept evidence from any TEE, ZK, optimistic, or restaked provider whose evidence format is documented. Adding a new TEE vendor or a new ZK proof system is an editorial change; the spec evolves to recognize new modes without breaking existing records.

The dispute resolution interface MUST be implementable on at least two independent settlement chains.

## 5. Wire format

The ValidationRecord JSON Schema is at `spec/wire/validation-record.schema.json`.

A canonical Solidity interface for on-chain Validation Registry contracts (compatible with ERC-8004) is at `spec/wire/validation-registry.sol`.

## 6. Security considerations

**Attestation forgery.** An adversary forges a TEE attestation. Mitigation: vendor-pinned root CAs, hardware-backed signing keys per TEE, X.509 chain validation enforced.

**ZK proof system soundness.** The ZK system has a soundness flaw. Mitigation: only widely-deployed and audited systems are recommended (Plonky3, Risc Zero, Groth16-on-bn254). New systems require an editorial decision before normative recognition.

**Watcher coverage.** Optimistic mode requires honest watchers. Mitigation: the spec requires `challenge_endpoint` to be public and well-known; clients SHOULD treat optimistic records as not-yet-final until the challenge window elapses.

**Operator collusion.** Restaked mode degrades if more than 1/3 of operators collude. Mitigation: operator selection across independent staking domains; slashing conditions enforced on the underlying restaking layer.

**Replay.** A ValidationRecord is replayed against a different work. Mitigation: `binding` (in TEE mode) and `transport_refs` bind the attestation to the specific work; replay against different work fails verification.

**Mode confusion.** A record claims TEE mode but supplies ZK evidence. Mitigation: `mode` is mandatory and dispatch is mode-strict; mismatched evidence MUST fail verification.

**Settlement non-finality.** A settlement leg references a payment that is later reversed (chargeback, chain reorg). Mitigation: settlement legs MUST reference settlement-layer-final transactions; for chains with probabilistic finality (Ethereum), the spec recommends waiting `12 + N` blocks before treating the record as final.

## 7. Implementation notes

The four modes coexist by design. An agent that runs inference inside a TEE and emits a ZK proof of a small post-condition has a record with `mode=tee-attested` and an `extensions.zk_post_condition` proof; the verifier MAY check both. Hybrid validation is encouraged where it adds defensive depth.

Existing on-chain registries (ERC-8004 on Ethereum mainnet) are normative storage targets. A ValidationRecord that lives on ERC-8004 with the OAN envelope as on-chain calldata is a fully-conformant record.

The reference Tenzro implementation provides `zk-proven` (`tenzro-zk`: one statement verified in three proof systems, Plonky3 over KoalaBear and over Goldilocks, and Halo2), `tee-attested` (`tenzro-tee`: TDX, SEV-SNP and Nitro, with NVIDIA GPUs only alongside one of them) and native `optimistic` validation of inference; it does not implement `restaked`. `implementations/tenzro.md` has the details. Other implementations are encouraged.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174.*
- IETF. *RFC 8785: JSON Canonicalization Scheme.*
- IETF. *RFC 5280: X.509 v3 PKIX.*
- CAIP. *CAIP-2: Blockchain ID Specification.*
- CAIP. *CAIP-19: Asset Type and Asset ID Specification.*
- CAIP. *CAIP-122: Sign-In With X.*
- C2PA. *C2PA Technical Specification 2.x.*
- TNIP-001 OAN Resolver.
- TNIP-003 OAN Mesh.
- TNIP-008 OAN Compute.

### 8.2 Informative

- Ethereum. *ERC-8004: Trustless Agents.* Mainnet 2026-01-29.
- Intel. *Trust Domain Extensions (TDX) Attestation Specification.*
- AMD. *Secure Encrypted Virtualization with Secure Nested Paging (SEV-SNP).*
- AWS. *AWS Nitro Enclaves Attestation.*
- NVIDIA. *NVIDIA Remote Attestation Service (NRAS).*
- Plonky3. *Plonky3 Specification.*
- RISC Zero. *zkVM Specification.*
- EZKL. *ZK Inference for ML.*
- Lagrange. *DeepProve.*
- EigenLayer. *AVS Specification.*
- Arbitrum. *BoLD Dispute Protocol.*
