# TNIP-008: OAN Compute

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Compute specifies a wire-level descriptor for inference-and-compute providers on the agent web. A `ProviderCard` advertises a provider's models, GPU/accelerator capacity, per-modality and per-tier pricing, latency SLAs, regions, attestation modes, and transport endpoints. The card composes with TNIP-001 (the same DID resolves both an AgentCard and a ProviderCard) and feeds TNIP-004 (Discover queries gain a `compute` filter block) and TNIP-005 (ValidationRecords gain `work_kind=inference` evidence sub-fields). The spec does not pick a winner among GPU markets, model formats, or proof-of-inference systems; ProviderCards from Bittensor subnets, io.net, Akash, Render, Aethir, Together, Fireworks, Replicate, Modal, Baseten, RunPod, Lambda, Vast.ai, Hugging Face Inference, Cloudflare Workers AI, AWS Bedrock, Azure AI Foundry, Vertex AI, and Tenzro Network — or any conformant operator — coexist on the same wire.

## 3. Motivation

OAN v0.1 covers naming (TNIP-001), skills (TNIP-002), durable storage (TNIP-003), discovery (TNIP-004), validation (TNIP-005), federation (TNIP-006), and handles (TNIP-007). It does not cover the compute substrate that *runs* agents and serves their inference. A user who asks "find me an inference provider for Llama-3.1-70B at less than $1 per million tokens with TEE attestation in EU-region" cannot express that query in TNIP-004; the IndexCard's `supported_filters` list cannot reach into provider-specific data because no wire format surfaces it.

This is the largest single primitive missing from the agent-web standards stack. None of MCP, A2A, ERC-8004, AGNTCY's OASF, Microsoft Open Agentic Web, or LF AAIF specifies a compute-provider directory format. Bittensor has 100+ subnets [VERIFY] but each is a vertical silo with proprietary scoring. io.net, Akash, Render, Aethir each ship proprietary APIs. OpenRouter is centralized.

OAN Compute fills the vacuum. It specifies the wire format only — pricing schedules, capacity descriptors, attestation declarations, transport endpoints — and remains silent on ranking, marketplace dynamics, settlement-chain choice, and operator selection. Those are the implementor's product.

The result: a query against any conformant Discover index can return a heterogeneous mix of compute providers across substrates; a client can verify a provider's attestation claims through TNIP-005; and a settlement layer can audit-trail inference work without trusting any single substrate.

## 4. Specification

### 4.1 The ProviderCard

A compute provider publishes a `ProviderCard` at `/.well-known/tn/provider-card.json` (HTTP-resolvable DIDs) or at the location defined by the DID method.

| Field | Required | Description |
|---|---|---|
| `did` | MUST | Provider DID; resolves an AgentCard via TNIP-001. |
| `version` | MUST | Card version. |
| `issued_at` | MUST | ISO 8601 UTC. |
| `expires_at` | MUST | ISO 8601 UTC. |
| `models` | MUST | Array of `ModelOffering` objects (§4.2). |
| `capacity` | MUST | `Capacity` object (§4.3). |
| `pricing` | MUST | Array of `PriceSchedule` objects (§4.4). |
| `latency_slas` | SHOULD | Per-model SLA quotes (§4.5). |
| `regions` | SHOULD | Array of region descriptors (§4.6). |
| `attestation_modes` | MUST | Subset of TNIP-005 modes the provider can produce per inference. At minimum `["none"]`; conformance for verifiable inference requires at least one of `tee-attested` or `zk-proven`. |
| `inference_locality` | SHOULD | Array of `edge`, `private-cloud`, `public-cloud` per offering. |
| `transport_endpoints` | MUST | Array of transport endpoints (§4.7). |
| `payments` | MUST | Reuses AgentCard `payments` array format (per TNIP-001 schema). |
| `signature` | MUST | Detached signature, JCS-canonicalized. |

The schema is at `spec/wire/provider-card.schema.json`.

### 4.2 ModelOffering

A `ModelOffering` describes one model the provider serves:

| Sub-field | Required | Description |
|---|---|---|
| `model_id` | MUST | Stable identifier (e.g., `llama-3.1-70b-instruct`, `qwen3-235b-a22b`, `claude-sonnet-4-6`). |
| `model_hash` | SHOULD | Content hash of the model weights (multibase-encoded SHA-256 or BLAKE3). When present, MUST match the hash that VAR-RECORD inference evidence will commit to. |
| `model_format` | MUST | One of `gguf`, `safetensors`, `onnx`, `mlx`, `tensorrt`, `vllm-config`, `proprietary`. |
| `license` | MUST | SPDX identifier or string `proprietary`. |
| `modalities` | MUST | Array; subset of `text`, `vision`, `audio`, `video`, `forecast`, `embedding`. |
| `max_context_tokens` | SHOULD | Maximum context window. |
| `quantization` | MAY | e.g., `fp16`, `bf16`, `fp8`, `int4`, `awq`, `gptq`. |
| `tool_use_class` | MAY | One of `none`, `function-calling`, `computer-use`, `code-interpreter`. |
| `eval_refs` | MAY | Array of `{benchmark, score, evidence_uri}` references. |

A provider MAY serve fine-tuned variants. A fine-tune is a separate `ModelOffering` with its own `model_id` and `model_hash`; it MAY reference its base via `extensions.base_model_id`.

### 4.3 Capacity

| Sub-field | Required | Description |
|---|---|---|
| `accelerator_class` | MUST | Coarse class. RECOMMENDED set: `cpu`, `gpu-consumer`, `gpu-datacenter`, `gpu-h100`, `gpu-h200`, `gpu-b200`, `gpu-mi300x`, `tpu`, `tee-cpu`, `tee-gpu`, `npu-edge`. |
| `accelerator_count` | MUST | Integer. |
| `max_qps` | SHOULD | Aggregate sustained queries per second. |
| `max_concurrent_sessions` | SHOULD | Concurrent session ceiling. |
| `max_batch` | MAY | Maximum batch size for batched inference. |

The spec deliberately uses coarse classes rather than enumerating every SKU. Implementations MAY add finer-grained classes via `extensions.accelerator_sku`.

### 4.4 PriceSchedule

A `PriceSchedule` is per-model, per-tier:

| Sub-field | Required | Description |
|---|---|---|
| `model_id` | MUST | The `ModelOffering.model_id` this schedule applies to. |
| `unit` | MUST | Unit identifier (e.g., `usdc:1e-6`, `eth:1e-18`, `tnzo:1e-18`). |
| `chain` | MAY | CAIP-2 chain id of the settlement asset. |
| `input_token_price` | SHOULD | Decimal string per million input tokens. |
| `output_token_price` | SHOULD | Decimal string per million output tokens. |
| `cached_token_price` | MAY | Discount price for prompt-cache hits. |
| `image_token_price` | MAY | For vision models. |
| `audio_second_price` | MAY | For audio models. |
| `video_second_price` | MAY | For video models. |
| `embedding_price` | MAY | Per million embedding tokens. |
| `gpu_hour_price` | MAY | For raw-GPU rental. |
| `tier` | MAY | One of `free`, `standard`, `priority`, `dedicated`. |
| `latency_tier` | MAY | One of `best-effort`, `interactive`, `realtime`. |
| `batch_discount` | MAY | Decimal multiplier for batched inference (e.g., `0.5` = 50% off). |

All numeric prices are decimal strings in the unit's smallest denomination, as in AgentCard payment endpoints. A provider that serves a model free of charge sets `tier=free` and zero prices for the relevant fields.

### 4.5 LatencySLA

| Sub-field | Required | Description |
|---|---|---|
| `model_id` | MUST | The model the SLA applies to. |
| `p50_ms` | SHOULD | Median end-to-end latency. |
| `p99_ms` | SHOULD | 99th-percentile end-to-end latency. |
| `ttft_ms` | SHOULD | Time-to-first-token (streaming). |
| `availability_pct` | MAY | Decimal in [0, 1]. |

### 4.6 Region descriptor

| Sub-field | Required | Description |
|---|---|---|
| `region_id` | MUST | ISO-3166-1 alpha-2 country code, ISO-3166-2 subdivision code, or a free-form identifier prefixed `x-` for non-political regions (e.g., `x-eu-west`). |
| `endpoint` | SHOULD | Region-specific endpoint URL; if absent, the top-level `transport_endpoints` apply. |
| `data_residency` | MAY | One of `local`, `regional`, `global`. |

### 4.7 Transport endpoints

| Sub-field | Required | Description |
|---|---|---|
| `protocol` | MUST | One of `openai-compat`, `anthropic-messages`, `mcp`, `a2a`, `grpc`, `native`. |
| `url` | MUST | HTTPS endpoint. |
| `streaming` | MAY | Boolean; default `true`. |
| `auth` | MAY | Object describing auth type (`bearer`, `signed-request`, `payment-proof`, `none`). |

A ProviderCard MUST advertise at least one OpenAI-compatible (`openai-compat`) or A2A endpoint; this gives baseline interoperability. Native and proprietary endpoints MAY be additionally listed.

### 4.8 Composition with TNIP-004 (Discover)

A Discover query MAY include a `filters.compute` block (already defined in `spec/wire/discover-query.schema.json`):

```json
"compute": {
  "model_id": "llama-3.1-70b-instruct",
  "max_input_token_price": {"unit": "usdc:1e-6", "amount": "500"},
  "min_attestation_mode": "tee-attested",
  "max_p99_ms": 800,
  "regions": ["eu-west", "us-east"],
  "inference_locality": ["public-cloud", "private-cloud"]
}
```

A conformant index MUST evaluate the `compute` filter against ProviderCards in its corpus. An index MAY refuse compute queries (returning `verifiability-not-supported` or an empty result with relaxation metadata) but MUST NOT silently relax filters.

A Discover result that points to a compute provider includes a `provider_card` citation per `spec/wire/discover-response.schema.json` `citations[].type=provider_card`.

### 4.9 Composition with TNIP-005 (Validation)

A `ValidationRecord` for `work_kind=inference` MUST populate the `inference_evidence` block (already defined in `spec/wire/validation-record.schema.json`):

| Sub-field | Required | Description |
|---|---|---|
| `model_hash` | SHOULD | The `ModelOffering.model_hash` actually run. Mismatch with the ProviderCard's claim is a fail-verification condition. |
| `prompt_hash` | MUST | Hash of the canonical prompt (after any provider-side templating). |
| `output_hash` | MUST | Hash of the output. |
| `tokens_in` | SHOULD | Counted by provider. |
| `tokens_out` | SHOULD | Counted by provider. |
| `kv_cache_root` | MAY | Content-addressed cache root for cacheable runs. |

For verifiable inference, the ValidationRecord's `mode` field selects the attestation: `tee-attested` for confidential-compute providers (Intel TDX, AMD SEV-SNP, NVIDIA CC), `zk-proven` for ZK-of-inference systems (EZKL, Lagrange DeepProve, ORA, Modulus). The `evidence` block follows TNIP-005 §4.3 / §4.4 unchanged.

A provider that advertises `attestation_modes: ["tee-attested"]` MUST be able to produce a tee-attested ValidationRecord on request. Failure to produce attestation when advertised is a conformance failure.

### 4.10 Sessions and streaming

OAN Compute does not specify session semantics or streaming wire formats. Streaming is the responsibility of the chosen `transport_endpoints[].protocol` (OpenAI's SSE, Anthropic's events, MCP's streams, A2A's events).

A provider that wishes to expose KV-cache state across requests does so via `kv_cache_root` in the `inference_evidence` block; the on-the-wire transfer of cache state is implementation-defined and out of scope.

### 4.11 Vendor neutrality (normative)

A ProviderCard MUST NOT mandate a vendor-specific model format, accelerator vendor, settlement chain, or attestation provider. Field values are open enumerations; any provider whose values are documented and whose evidence format is documented (per TNIP-005 §4.9) is conformant.

A ProviderCard MUST NOT carry org-specific top-level field names. Vendor-specific extensions live under `extensions.<vendor>` per the standard OAN convention.

A Discover index MUST tolerate ProviderCards from any conformant provider; an index that filters by operator origin (e.g., refuses to index providers outside one substrate) MUST declare this in its `inclusion_criteria`. Opaque exclusion is non-conformant.

A provider MAY operate its own Discover index over its own ProviderCards plus federated ProviderCards from other operators. The protocol does not pick a canonical compute index.

## 5. Wire format

Schemas at:
- `spec/wire/provider-card.schema.json`

Composes with:
- `spec/wire/discover-query.schema.json` — `filters.compute` block.
- `spec/wire/discover-response.schema.json` — `citations[].type = provider_card`.
- `spec/wire/validation-record.schema.json` — `inference_evidence` block.

## 6. Security considerations

**Attestation mismatch.** A provider claims `tee-attested` capability but serves untrusted compute. Mitigation: every inference work product carries a ValidationRecord per TNIP-005; clients SHOULD require `mode != none` for sensitive workloads and verify the chain.

**Pricing manipulation.** Provider advertises low prices then upcharges per request. Mitigation: pricing is on the signed ProviderCard; per-request pricing MUST match the schedule. Clients SHOULD record the ProviderCard `version` and `signed_at` along with each invocation for audit.

**Capacity overcommitment.** Provider advertises capacity it cannot deliver. Mitigation: ValidationRecord rates surface in TNIP-004 result rankings; persistent overcommitters drop in rank. The protocol does not enforce; the index ranks.

**Region falsification.** Provider claims EU residency but routes to US infrastructure. Mitigation: regions MAY be paired with TEE attestation that includes geolocation evidence (e.g., RFC 5905-style time + GPS-attested-by-secure-element). Where legal residency matters, clients SHOULD require region-bound attestation, not just the ProviderCard claim.

**Model substitution.** Provider claims to serve `llama-3.1-70b-instruct` but routes to a smaller model. Mitigation: ZK-proof-of-inference (EZKL, Lagrange) commits to the model hash; TEE attestation includes the loaded model measurement. The `inference_evidence.model_hash` field provides the cryptographic binding.

**Cross-tenant data leakage.** Provider serves multiple tenants on shared accelerators without isolation. Mitigation: `attestation_modes: ["tee-attested"]` providers run inside confidential-compute enclaves; non-TEE providers cannot make this claim and clients SHOULD flag accordingly for sensitive data.

**Side-channel attacks on shared GPUs.** TEE-on-GPU is newer than TEE-on-CPU; side channels are an active research area. Mitigation: `attestation_modes` is open-enumeration; future enclave-on-accelerator hardening MAY be reflected in extended modes.

**Squatting popular model_ids.** A bad-actor provider claims `claude-sonnet-4-6` they do not run. Mitigation: `model_hash` (when present) is the cryptographic binding; clients SHOULD prefer providers with hash bindings, and ValidationRecord re-execution against the claimed hash exposes mismatches.

**Settlement-chain fragmentation.** Provider denominates pricing in a chain a client cannot pay on. Mitigation: providers SHOULD support multiple chains via multiple `PriceSchedule` entries; clients SHOULD prefer providers supporting their settlement chain. A payment-router IPN (proposed in `gap-analysis-2026-05`) addresses cross-chain settlement.

## 7. Implementation notes

A minimum-viable ProviderCard is ~150 lines of JSON for a single-model, single-region provider. A multi-model multi-region provider scales linearly.

Existing inference platforms can produce a ProviderCard from existing metadata:

- OpenAI-compatible providers can derive `models[]` and `pricing[]` from their `/v1/models` listing plus their pricing JSON.
- Bittensor subnets can publish a ProviderCard per validator, with `attestation_modes` reflecting whether the subnet runs in TEE.
- Decentralized GPU markets (io.net, Akash, Render, Aethir) can publish a ProviderCard per node, with `accelerator_class` reflecting the node's GPU.

A reference Discover index implementation indexes ProviderCards from federated registries (per TNIP-006) and serves the `filters.compute` block. The Tenzro Network reference implementation publishes ProviderCards for every node in its federated inference mesh; other Discover operators MAY index those alongside ProviderCards from additional operators.

For TEE-attested inference, the binding from the TEE attestation to the inference run is critical. A provider running NVIDIA confidential computing inside a TDX VM has a two-level attestation chain (CPU TEE → GPU TEE); the attestation document MUST cover both levels. The TNIP-005 `evidence.binding` field is where this composite attestation is committed.

For ZK-of-inference, EZKL, Lagrange DeepProve, and ORA produce proofs whose verifying-key identifiers belong in the ValidationRecord's `evidence.verifying_key_id`. The ProviderCard's `attestation_modes: ["zk-proven"]` is the standing offer; the per-inference record carries the actual proof.

For free-tier serving, the ProviderCard's `pricing[].tier=free` is conformant; the ValidationRecord's `settlement` block MAY reference a zero-amount transaction or be omitted only if the provider's pricing schedule explicitly permits no-settlement work.

The reference Tenzro implementation produces ProviderCards via the `tenzro-model::ModelRegistry` plus `tenzro-tee` (TDX/SEV-SNP/Nitro/NVIDIA CC) for `attestation_modes` enforcement. Other implementations are encouraged.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174.*
- IETF. *RFC 8785: JSON Canonicalization Scheme.*
- TNIP-001 OAN Resolver.
- TNIP-004 OAN Discover.
- TNIP-005 OAN Validation.

### 8.2 Informative

- Anthropic. *Model Context Protocol.*
- Google / LF AAIF. *Agent-to-Agent Protocol.*
- OpenAI. *OpenAI Chat Completions API.*
- Bittensor. *Subnet specification.*
- io.net. *Decentralized GPU compute network.*
- Akash Network. *Decentralized cloud compute marketplace.*
- Render Network. *GPU rendering and compute.*
- Aethir. *Enterprise GPU-as-a-service.*
- OpenRouter. *Model-routing API.*
- Together AI, Fireworks, Replicate, Modal, Baseten, RunPod, Lambda, Vast.ai. *Inference providers.*
- Hugging Face. *Inference Endpoints.*
- Cloudflare Workers AI. *Edge inference.*
- AWS Bedrock, Azure AI Foundry, Google Vertex AI. *Hyperscaler inference.*
- Intel TDX, AMD SEV-SNP, NVIDIA Confidential Computing. *TEE specifications.*
- EZKL, Lagrange DeepProve, ORA, Modulus. *ZK-of-inference systems.*
- vLLM, SGLang, Mooncake, LMCache, NVIDIA Dynamo. *Inference-serving infrastructure.*
- Chain Agnostic Standards Alliance. *CAIP-2 Blockchain ID.*
