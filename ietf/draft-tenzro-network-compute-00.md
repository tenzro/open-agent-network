---
title: "Open Agent Network Compute: Provider Cards for Inference and Accelerator Capacity"
abbrev: "OAN Compute"
docname: draft-tenzro-network-compute-00
category: std
date: 2026-05
ipr: trust200902
area: Applications and Real-Time
workgroup: Independent Submission
keyword:
  - agents
  - inference
  - compute
  - agent web
stand_alone: yes
pi: [toc, sortrefs, symrefs]
author:
  -
    ins: Tenzro Foundation Editorial Board
    name: Tenzro Foundation Editorial Board
    organization: Tenzro Foundation
    email: standards@tenzro.com
normative:
  RFC2119:
  RFC8174:
  RFC8785:
  W3C-DID:
    title: "Decentralized Identifiers (DIDs) v1.0"
    target: https://www.w3.org/TR/did-core/
    date: 2022
informative:
  TNIP-001:
    title: "OAN Resolver"
    target: https://github.com/tenzro/open-agent-network/blob/main/spec/01-resolver.md
  TNIP-005:
    title: "OAN Validation"
    target: https://github.com/tenzro/open-agent-network/blob/main/spec/05-validation.md
  TNIP-008:
    title: "OAN Compute"
    target: https://github.com/tenzro/open-agent-network/blob/main/spec/08-compute.md
---

# Abstract

This document specifies OAN Compute: a provider-card format describing inference and accelerator capacity available on the agent web. A ProviderCard advertises the models a provider hosts, the accelerator classes available, the price schedule per modality and tier, latency SLAs, geographic regions, attestation modes (per OAN Validation), inference locality, and transport endpoints. ProviderCards compose with Resolver (TNIP-001), Discover (TNIP-004), and Validation (TNIP-005); a discovery query can filter on attestation mode and price ceiling, returning a ranked list of provider+model pairs that satisfy the constraint.

# Status of This Memo

This Internet-Draft is submitted in full conformance with the provisions of BCP 78 and BCP 79.

Internet-Drafts are working documents of the Internet Engineering Task Force (IETF). The list of current Internet-Drafts is at <https://datatracker.ietf.org/drafts/current/>.

Internet-Drafts are draft documents valid for a maximum of six months and may be updated, replaced, or obsoleted by other documents at any time. It is inappropriate to use Internet-Drafts as reference material or to cite them other than as "work in progress."

# Conventions and Definitions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as described in BCP 14 {{RFC2119}} {{RFC8174}} when, and only when, they appear in all capitals.

This document uses the following terms:

- **Provider**: An entity that hosts models for inference.
- **ProviderCard**: A signed JSON document published by a provider describing offered models and capacity.
- **ModelOffering**: A single model exposed by a provider.
- **Accelerator class**: A coarse hardware tier (e.g., `gpu-h100`, `gpu-h200`, `gpu-b200`, `gpu-mi300x`, `tpu`, `tee-cpu`, `tee-gpu`, `npu-edge`).

# Introduction

The agent web requires inference. Today, an agent that needs a frontier-model completion either self-hosts (rare), calls a closed inference vendor through a proprietary API (most), or uses a federated proxy. None of these options compose with agent identity, agent payment, or agent verification. None expose a discoverable catalog with attestation modes a verifier can enforce.

This document specifies the wire format that lets any provider publish a ProviderCard, lets discovery indices include compute filters in their queries, and lets validators bind inference outputs to specific provider+model+attestation triples.

# ProviderCard

A ProviderCard is a JSON object signed by the provider's DID per {{TNIP-001}}. The schema is at `spec/wire/provider-card.schema.json`. Required top-level fields:

- `did`: Provider DID.
- `version`: Card version.
- `models[]`: Array of ModelOffering objects.
- `regions[]`: Geographic regions (ISO-3166).
- `attestation_modes[]`: Subset of {`none`, `tee-attested`, `zk-proven`, `optimistic`, `restaked`}.
- `inference_locality`: One of `same-region-as-data`, `same-jurisdiction`, `any`.
- `transport_endpoints[]`: Endpoints by transport class (`openai-compat`, `anthropic-messages`, `mcp`, `a2a`, `grpc`, `native`).
- `payments[]`: Payment endpoints per TNIP-001.
- `signature`: Detached signature.

## ModelOffering

Each `models[]` entry contains:

- `model_id`: Stable model identifier within the provider.
- `model_hash`: Content hash of model weights, or hash of model card for proprietary models.
- `model_format`: One of `gguf`, `safetensors`, `onnx`, `mlx`, `tensorrt`, `vllm-config`, `proprietary`.
- `license`: SPDX identifier or `proprietary`.
- `modalities[]`: One or more of `text`, `vision`, `audio`, `video`, `embedding`, `forecast`.
- `max_context_tokens`: Integer.
- `quantization`: e.g., `bf16`, `fp8`, `int4`, `mixed`.
- `tool_use_class`: One of `none`, `function-calling`, `computer-use`, `code-interpreter`.
- `eval_refs[]`: Optional benchmark references (`{benchmark, score, attestation_did}`).
- `capacity`: `{accelerator_class, accelerator_count, max_qps}`.
- `price_schedule`: Per-modality, per-tier pricing.
- `latency_sla`: `{p50_ms, p95_ms, p99_ms}` per region.

# Composition

## With Discover (TNIP-004)

A DiscoverQuery MAY include a `filters.compute` block restricting results by `model_id`, `max_input_token_price`, `min_attestation_mode`, `max_p99_ms`, `regions[]`, `inference_locality`. Indices that index ProviderCards return matching `provider_card` citations.

## With Validation ({{TNIP-005}})

A ValidationRecord with `work_kind=inference` MUST carry an `inference_evidence` block that binds the output to the provider+model+prompt. The block carries `{provider_did, model_id, model_hash, prompt_hash, output_hash}` and is verifiable by replay or attestation per the chosen mode.

# Security Considerations

## Misadvertised capacity

A provider advertises capacity it cannot deliver. Mitigation: ValidationRecords accumulate over time; discovery indices weight providers by recent fulfillment success rate.

## Price manipulation

Stale price schedules. Mitigation: ProviderCards have `expires_at`; clients reject stale cards.

## Model substitution

A provider claims a frontier model and serves a smaller one. Mitigation: `model_hash` is content-addressed for open weights; for proprietary models, attestation modes (`tee-attested` with model-binding measurement, `zk-proven` of the inference computation) provide cryptographic binding.

## Region misdeclaration

A provider claims `eu-west` and serves from `us-east`. Mitigation: TEE attestations include geographic metadata in some vendors; `tee-attested` with platform-vouched region is the high-assurance path.

# IANA Considerations

This document requests no IANA actions.

# References

## Normative References

- {{RFC2119}}
- {{RFC8174}}
- {{RFC8785}}
- {{W3C-DID}}

## Informative References

- {{TNIP-001}}
- {{TNIP-005}}
- {{TNIP-008}}

# Acknowledgments

The OAN protocol family is the work of an open editorial process.
