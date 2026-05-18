# TNIP-002: OAN Skills

**Status:** Draft.
**Editor:** Tenzro Foundation editorial board.
**Date:** 2026-05.
**Spec version:** 0.1.

## 1. Status

Draft.

## 2. Abstract

OAN Skills specifies a portable manifest format for agent procedural memory — packaged "how to do task X" artifacts that an agent loads on demand. A skill is a directory tree with a `SKILL.toml` manifest, a `README.md` for human consumption, and `tools/` and `prompts/` subtrees. Manifests carry a name, semver version, license, input/output JSON Schemas, required transports and payments, and a content-addressed body hash. Skill manifests MUST validate against `spec/wire/skill-manifest.schema.json`. A skill is addressable by `<did>/<skill-name>@<version>` and by content hash. Skills MUST NOT execute on load; execution is gated on the agent's policy engine.

## 3. Motivation

Anthropic Agent Skills (released late 2025) demonstrated that procedural memory packaged as a structured artifact is the right unit of agent capability. Cursor Rules, Cline custom instructions, GitHub Copilot Skills, and a half-dozen other vendor formats cover the same territory with incompatible packaging. An agent that wants to learn a new task today must be re-authored per vendor.

OAN Skills specifies a portable format. A skill written for OAN MUST run on any conformant agent runtime; a skill imported from a vendor format SHOULD be transformable to OAN Skills via a documented mapping.

## 4. Specification

### 4.1 Skill directory layout

A skill is a directory tree:

```
my-skill/
├── SKILL.toml          # manifest (required)
├── README.md           # human-readable docs (required)
├── tools/              # optional executables / tool definitions
│   └── ...
├── prompts/            # optional prompt templates
│   └── ...
├── examples/           # optional input/output examples
│   └── ...
└── tests/              # optional conformance tests
    └── ...
```

Only `SKILL.toml` and `README.md` are required. Other directories are conventional; implementations MAY add more.

### 4.2 The SKILL.toml manifest

The manifest format is TOML (RFC-de-facto via toml-lang.org). The full schema (translated to JSON Schema) is at `spec/wire/skill-manifest.schema.json`.

```toml
# SKILL.toml — OAN Skills v0.1
[skill]
name        = "canton-trade-settler"
version     = "1.2.3"
description = "Settles a Canton DAML trade against an Ethereum USDC payment."
license     = "Apache-2.0"

[skill.author]
did   = "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e"
name  = "Acme Settlement Co."
email = "skills@acme.example"

[skill.runtime]
transports = ["mcp", "a2a"]
payments   = ["ap2", "x402"]   # required to execute; "none" if free
modalities = ["text"]          # text | vision | audio | video | forecast | embedding

[skill.inputs]
schema = "schemas/inputs.json" # JSON Schema, relative to skill root

[skill.outputs]
schema = "schemas/outputs.json"

[skill.body]
hash      = "sha256-3b1e4a8b9a1fc1f4a8d03b1ec1f4a8d03b1e4a8b9a1fc1f4a8d03b1e4a8b9a1f"
algorithm = "sha256"

[[skill.dependencies]]
did     = "did:tn:8a1fc1f4-a8d0-3b1e-4a8b-9a1fc1f4a8d0"
name    = "ethereum-usdc-transfer"
version = ">=2.0.0,<3.0.0"

[skill.signature]
type              = "Ed25519Signature2020"
created           = "2026-05-01T00:00:00Z"
verificationMethod = "did:tn:c1f4a8d0-3b1e-4a8b-9a1f-c1f4a8d03b1e#key-1"
proofValue        = "z3kBQ4..."
```

### 4.3 Required fields

| Field | Type | Required | Description |
|---|---|---|---|
| `skill.name` | string | MUST | Lowercase, hyphenated, regex `^[a-z][a-z0-9-]{1,62}$`. |
| `skill.version` | string | MUST | Semantic version (semver.org). |
| `skill.description` | string | MUST | One-sentence summary, max 256 chars. |
| `skill.license` | string | MUST | SPDX identifier. |
| `skill.author.did` | string | MUST | Author DID (resolved per TNIP-001). |
| `skill.runtime.transports` | array | MUST | At least one of `mcp`, `a2a`. |
| `skill.runtime.payments` | array | MUST | One of `ap2`, `x402`, `mpp`, `acp`, `none`. |
| `skill.runtime.modalities` | array | MUST | One or more of the OAN-recognized modalities. |
| `skill.inputs.schema` | string | MUST | Relative path to inputs JSON Schema. |
| `skill.outputs.schema` | string | MUST | Relative path to outputs JSON Schema. |
| `skill.body.hash` | string | MUST | Content-addressed hash of the skill body archive. |
| `skill.body.algorithm` | string | MUST | Hash algorithm (`sha256` or `blake3`). |
| `skill.signature` | table | MUST | Detached signature per W3C VC Data Integrity. |
| `skill.dependencies` | array of tables | MAY | Cross-skill dependencies. |
| `skill.sandbox` | table | MAY | Execution-environment requirements per §4.4a. |
| `skill.runtime_requirements` | table | MAY | Runtime requirements (context window, tool-use class) per §4.4b. |

### 4.4a Sandbox declaration

A skill MAY declare its execution-environment requirements via `[skill.sandbox]`:

```toml
[skill.sandbox]
isolation  = "vm"           # process | vm | tee
egress     = "allowlist"    # none | allowlist | any
filesystem = "rw-tmp"       # ro | rw-tmp | persistent
egress_allowlist = ["api.acme.com:443", "settlement.example.org:443"]
```

| Field | Required | Description |
|---|---|---|
| `isolation` | MUST | One of `process`, `vm`, `tee`. `process` = subprocess (E2B-style); `vm` = VM/microVM (Modal/Firecracker); `tee` = confidential-compute enclave. |
| `egress` | MUST | One of `none`, `allowlist`, `any`. |
| `filesystem` | MUST | One of `ro`, `rw-tmp`, `persistent`. |
| `egress_allowlist` | MAY | List of `host:port` entries when `egress=allowlist`. |
| `accelerator` | MAY | One of the accelerator classes from TNIP-008 §4.3 (e.g., `gpu-h100`). |

A loader MUST refuse to execute a skill whose sandbox requirements exceed the policy of the calling agent (e.g., a skill demanding `egress=any` in a deployment that mandates `egress=allowlist`). This composes with TNIP-005 TEE-attested mode: a skill declaring `isolation=tee` MUST run in a TEE-attested provider per TNIP-008.

### 4.4b Runtime requirements

A skill MAY declare runtime requirements via `[skill.runtime_requirements]`:

| Field | Required | Description |
|---|---|---|
| `min_context_tokens` | MAY | Minimum context window the skill expects. |
| `tool_use_class` | MAY | One of `none`, `function-calling`, `computer-use`, `code-interpreter`. |
| `min_provider_attestation` | MAY | Minimum TNIP-005 mode the provider MUST satisfy (`none`, `tee-attested`, `zk-proven`). |
| `eval_refs` | MAY | Array of `{benchmark, min_score}` requirements. |

These addresses `gap-analysis-2026-05` M8.

### 4.4 Skill identity

A skill is addressable by:

1. `<author.did>/<skill.name>@<skill.version>` — the canonical NIA (Name-Identity-Author) tuple.
2. `<skill.body.hash>` — content-addressed.

Both forms MUST resolve to the same skill body. An implementation MUST refuse to load a skill whose computed body hash does not match `skill.body.hash`.

### 4.5 Loading and execution

A conforming skill loader:

- MUST validate the manifest against `spec/wire/skill-manifest.schema.json`.
- MUST verify the `skill.signature` against the author DID's public keys (resolved per TNIP-001).
- MUST verify the body hash.
- MUST refuse to load a skill whose license is not declared.
- MUST refuse to execute a skill whose required `payments` are not satisfied by the calling agent's payment authorization.
- MUST refuse to execute a skill whose required `transports` are not supported by the calling runtime.
- MUST gate execution on the calling agent's delegation scope (per TNIP-001 AgentCard's authorization fields). A skill that requires capability *X* but the agent is not authorized for *X* MUST NOT execute.

A skill MUST NOT execute as a side effect of being loaded. Loading is read-only; execution is gated.

### 4.6 Body content

The skill body is a tar archive of the skill directory (excluding `SKILL.toml` itself, since the manifest carries the hash). The archive format is `tar` with no compression at hash time; implementations MAY transport the body in compressed form (gzip, zstd) but the hash is computed over the uncompressed tar.

### 4.7 Versioning

Skill versions are semver. Breaking changes (input schema, output schema, required transports, required payments) MUST bump the major version. Additive changes MAY bump the minor version. Bug fixes MAY bump the patch version.

A dependent skill that pins `>=2.0.0,<3.0.0` MUST NOT load against version `3.0.0`.

### 4.8 Vendor neutrality (normative)

The skill manifest format MUST NOT carry vendor-specific fields in normative positions. An implementation MAY add fields under an `extensions.<vendor>` namespace; a conforming loader MUST preserve unknown extensions across re-export.

A skill MUST be runnable on at least two independent agent runtimes for promotion of this spec from Draft to Proposed.

## 5. Wire format

The JSON Schema is at `spec/wire/skill-manifest.schema.json`. It is normative; the TOML example in §4.2 is illustrative.

## 6. Security considerations

**Skill body tampering.** An adversary substitutes a malicious body for a benign manifest. Mitigation: `skill.body.hash` is content-addressed; loaders MUST verify before execution.

**Signature forgery.** An adversary publishes a skill under a victim's DID. Mitigation: `skill.signature` is verified against the author DID's keys per TNIP-001. A loader MUST NOT load a skill whose signature does not validate.

**Dependency confusion.** A malicious skill registers a name colliding with a benign skill. Mitigation: skill names are scoped to the author DID. `did:tn:foo/canton-trade-settler` and `did:tn:bar/canton-trade-settler` are different skills.

**Capability escalation.** A skill executes operations beyond its declared capabilities. Mitigation: the calling agent's policy engine gates execution against the declared inputs/outputs/payments/transports. A skill that attempts an operation outside its declared interface MUST be terminated.

**License confusion.** A skill is loaded into a deployment incompatible with its license. Mitigation: `skill.license` is mandatory; the loader MUST refuse to load a skill whose license conflicts with the deployment policy.

**Input validation.** A skill receives malformed inputs. Mitigation: the loader MUST validate inputs against `skill.inputs.schema` before invocation.

## 7. Implementation notes

A reference skill validator in Rust is at `reference/skills-validator/`. It is approximately 1,200 lines, including TOML parsing, JSON Schema validation, hash verification, and Ed25519 signature verification.

The choice of TOML for the manifest format is deliberate. TOML is the configuration format with the best human authoring ergonomics among the contenders (TOML, YAML, JSON, INI, HCL); JSON Schema validation is performed against an equivalent JSON representation produced by the TOML parser.

Migration from Anthropic Agent Skills (Markdown frontmatter) to OAN Skills is mechanical: parse the YAML frontmatter, emit equivalent TOML. A reference migration tool is left as future work.

The `extensions.<vendor>` namespace is the safety valve. Vendors who need vendor-specific fields (Anthropic claude-only hints, Cursor-only rules) put them under `extensions.anthropic`, `extensions.cursor`, etc. Loaders that don't understand the vendor strip the extension; the core manifest still validates.

## 8. References

### 8.1 Normative

- IETF. *RFC 2119 / RFC 8174: Key words for use in RFCs.*
- toml-lang.org. *TOML 1.0.0 Specification.*
- W3C. *Verifiable Credentials Data Integrity 1.0.*
- W3C. *Decentralized Identifiers (DIDs) v1.0.*
- TNIP-001 OAN Resolver.
- IETF. *Semantic Versioning 2.0.0* (semver.org).
- SPDX. *SPDX License List.*

### 8.2 Informative

- Anthropic. *Agent Skills.* 2025.
- Cursor. *Cursor Rules.*
- GitHub. *Copilot Skills.*
- Linux Foundation. *Model Context Protocol Specification.*
