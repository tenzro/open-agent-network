// oan-skills-validator — reference validator for OAN Skill manifests (TNIP-002).
// SPDX-License-Identifier: Apache-2.0

use anyhow::{anyhow, bail, Context, Result};
use clap::Parser;
use serde_json::Value as JsonValue;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const DEFAULT_SCHEMA: &str = include_str!(
    "../../../spec/wire/skill-manifest.schema.json"
);

#[derive(Parser, Debug)]
#[command(name = "oan-skills-validator")]
#[command(about = "Validate an OAN Skill (TNIP-002) directory.", long_about = None)]
struct Args {
    /// Path to the skill directory.
    skill_dir: PathBuf,

    /// Override schema path. If absent, uses the embedded copy of spec/wire/skill-manifest.schema.json.
    #[arg(long)]
    schema: Option<PathBuf>,

    /// Public key (multibase) of the author for signature verification. If absent, signature is parsed but not verified.
    #[arg(long)]
    pubkey: Option<String>,

    /// Strict SPDX license identifier check. Default is heuristic.
    #[arg(long)]
    spdx_strict: bool,
}

#[derive(Debug)]
enum Verdict {
    Ok,
    Structural(String),
    Schema(String),
    Hash(String),
    Signature(String),
    License(String),
}

impl Verdict {
    fn exit_code(&self) -> u8 {
        match self {
            Verdict::Ok => 0,
            Verdict::Structural(_) => 1,
            Verdict::Schema(_) => 2,
            Verdict::Hash(_) => 3,
            Verdict::Signature(_) => 4,
            Verdict::License(_) => 5,
        }
    }
}

fn main() -> ExitCode {
    let args = Args::parse();
    let verdict = run(&args).unwrap_or_else(|e| Verdict::Structural(e.to_string()));

    match &verdict {
        Verdict::Ok => println!("OK: skill {} is valid.", args.skill_dir.display()),
        Verdict::Structural(s) => eprintln!("STRUCTURAL: {s}"),
        Verdict::Schema(s) => eprintln!("SCHEMA: {s}"),
        Verdict::Hash(s) => eprintln!("HASH: {s}"),
        Verdict::Signature(s) => eprintln!("SIGNATURE: {s}"),
        Verdict::License(s) => eprintln!("LICENSE: {s}"),
    }

    ExitCode::from(verdict.exit_code())
}

fn run(args: &Args) -> Result<Verdict> {
    let manifest_path = args.skill_dir.join("SKILL.toml");
    let manifest_str = fs::read_to_string(&manifest_path)
        .with_context(|| format!("reading {}", manifest_path.display()))?;
    let manifest: toml::Value = toml::from_str(&manifest_str)
        .with_context(|| format!("parsing {}", manifest_path.display()))?;

    // Convert TOML → JSON for schema validation.
    let manifest_json: JsonValue = serde_json::to_value(&manifest)
        .with_context(|| "converting TOML manifest to JSON")?;

    // Schema validation.
    let schema_str = match &args.schema {
        Some(p) => fs::read_to_string(p)
            .with_context(|| format!("reading schema {}", p.display()))?,
        None => DEFAULT_SCHEMA.to_string(),
    };
    let schema_json: JsonValue = serde_json::from_str(&schema_str)
        .context("parsing schema as JSON")?;

    let compiled = jsonschema::JSONSchema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .compile(&schema_json)
        .map_err(|e| anyhow!("compiling schema: {e}"))?;

    if let Err(errors) = compiled.validate(&manifest_json) {
        let msgs: Vec<String> = errors.map(|e| format!("{e}")).collect();
        return Ok(Verdict::Schema(msgs.join("; ")));
    }

    let skill = manifest_json
        .get("skill")
        .ok_or_else(|| anyhow!("manifest missing [skill] table"))?;

    // Body hash check.
    let declared_hash = skill["body"]["hash"].as_str().unwrap_or("");
    let algorithm = skill["body"]["algorithm"].as_str().unwrap_or("");
    let computed_hash = compute_body_hash(&args.skill_dir, algorithm)?;
    if !hash_matches(declared_hash, &computed_hash) {
        return Ok(Verdict::Hash(format!(
            "declared {declared_hash}, computed {computed_hash}"
        )));
    }

    // License check.
    let license = skill["license"].as_str().unwrap_or("");
    if !is_known_spdx(license, args.spdx_strict) {
        return Ok(Verdict::License(format!("unknown SPDX identifier: {license}")));
    }

    // Runtime check.
    if let Err(e) = check_runtime(skill) {
        return Ok(Verdict::License(format!("runtime: {e}")));
    }

    // Sandbox check (TNIP-002 §4.4a) — optional table.
    if let Some(sandbox) = skill.get("sandbox") {
        if let Err(e) = check_sandbox(sandbox) {
            return Ok(Verdict::License(format!("sandbox: {e}")));
        }
    }

    // Signature check.
    if let Some(pk_multibase) = &args.pubkey {
        if let Err(e) = verify_signature(skill, pk_multibase, &manifest_str) {
            return Ok(Verdict::Signature(format!("{e}")));
        }
    }

    Ok(Verdict::Ok)
}

fn compute_body_hash(skill_dir: &Path, algorithm: &str) -> Result<String> {
    use std::io::Cursor;
    use walkdir::WalkDir;

    // Build a deterministic tar archive of the skill body excluding SKILL.toml.
    let mut buf = Vec::<u8>::new();
    {
        let mut tar = tar::Builder::new(Cursor::new(&mut buf));
        tar.mode(tar::HeaderMode::Deterministic);

        let mut entries: Vec<_> = WalkDir::new(skill_dir)
            .min_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.path().strip_prefix(skill_dir).unwrap_or(e.path());
                name.to_string_lossy() != "SKILL.toml"
            })
            .collect();
        entries.sort_by(|a, b| a.path().cmp(b.path()));

        for entry in entries {
            let rel = entry.path().strip_prefix(skill_dir)?;
            if entry.file_type().is_file() {
                let mut file = fs::File::open(entry.path())?;
                tar.append_file(rel, &mut file)?;
            } else if entry.file_type().is_dir() {
                let mut header = tar::Header::new_gnu();
                header.set_entry_type(tar::EntryType::Directory);
                header.set_size(0);
                header.set_mode(0o755);
                header.set_mtime(0);
                tar.append_data(&mut header, rel, std::io::empty())?;
            }
        }
        tar.finish()?;
    }

    match algorithm {
        "sha256" => {
            let mut h = Sha256::new();
            h.update(&buf);
            Ok(format!("sha256-{}", hex::encode(h.finalize())))
        }
        "blake3" => {
            let mut h = blake3::Hasher::new();
            h.update(&buf);
            Ok(format!("blake3-{}", hex::encode(h.finalize().as_bytes())))
        }
        other => bail!("unsupported hash algorithm: {other}"),
    }
}

fn hash_matches(declared: &str, computed: &str) -> bool {
    // Tolerate either "sha256-<hex>" form or bare hex.
    if declared == computed {
        return true;
    }
    if let Some(suffix) = declared.strip_prefix("sha256-") {
        if let Some(c) = computed.strip_prefix("sha256-") {
            return suffix.eq_ignore_ascii_case(c);
        }
    }
    if let Some(suffix) = declared.strip_prefix("blake3-") {
        if let Some(c) = computed.strip_prefix("blake3-") {
            return suffix.eq_ignore_ascii_case(c);
        }
    }
    false
}

fn is_known_spdx(id: &str, strict: bool) -> bool {
    // Heuristic list. Full SPDX validation lives behind --spdx-strict.
    const KNOWN: &[&str] = &[
        "Apache-2.0",
        "MIT",
        "BSD-2-Clause",
        "BSD-3-Clause",
        "MPL-2.0",
        "ISC",
        "CC0-1.0",
        "CC-BY-4.0",
        "CC-BY-SA-4.0",
        "Unlicense",
        "0BSD",
    ];
    if KNOWN.contains(&id) {
        return true;
    }
    if strict {
        false
    } else {
        // Heuristic: identifier-shaped string.
        !id.is_empty()
            && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '+'))
    }
}

fn check_runtime(skill: &JsonValue) -> Result<()> {
    let runtime = skill
        .get("runtime")
        .ok_or_else(|| anyhow!("missing [skill.runtime]"))?;

    let transports = runtime
        .get("transports")
        .and_then(|v| v.as_array())
        .ok_or_else(|| anyhow!("runtime.transports must be an array"))?;
    if transports.is_empty() {
        bail!("runtime.transports must be non-empty");
    }
    let valid_transports = ["mcp", "a2a"];
    for t in transports {
        let s = t.as_str().unwrap_or("");
        if !valid_transports.contains(&s) {
            bail!("unknown transport: {s}");
        }
    }

    let payments = runtime
        .get("payments")
        .and_then(|v| v.as_array())
        .ok_or_else(|| anyhow!("runtime.payments must be an array"))?;
    let valid_payments = ["ap2", "x402", "mpp", "acp", "none"];
    for p in payments {
        let s = p.as_str().unwrap_or("");
        if !valid_payments.contains(&s) {
            bail!("unknown payment protocol: {s}");
        }
    }

    let modalities = runtime
        .get("modalities")
        .and_then(|v| v.as_array())
        .ok_or_else(|| anyhow!("runtime.modalities must be an array"))?;
    let valid_modalities = ["text", "vision", "audio", "video", "forecast", "embedding"];
    for m in modalities {
        let s = m.as_str().unwrap_or("");
        if !valid_modalities.contains(&s) {
            bail!("unknown modality: {s}");
        }
    }

    Ok(())
}

fn check_sandbox(sandbox: &JsonValue) -> Result<()> {
    let isolation = sandbox
        .get("isolation")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("sandbox.isolation required"))?;
    if !["process", "vm", "tee"].contains(&isolation) {
        bail!("invalid sandbox.isolation: {isolation}");
    }

    let egress = sandbox
        .get("egress")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("sandbox.egress required"))?;
    if !["none", "allowlist", "any"].contains(&egress) {
        bail!("invalid sandbox.egress: {egress}");
    }

    let fs_mode = sandbox
        .get("filesystem")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("sandbox.filesystem required"))?;
    if !["ro", "rw-tmp", "persistent"].contains(&fs_mode) {
        bail!("invalid sandbox.filesystem: {fs_mode}");
    }

    Ok(())
}

fn verify_signature(skill: &JsonValue, pubkey_multibase: &str, raw_toml: &str) -> Result<()> {
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};

    let sig_obj = skill
        .get("signature")
        .ok_or_else(|| anyhow!("missing [skill.signature]"))?;
    let proof_value = sig_obj
        .get("proofValue")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("signature.proofValue required"))?;

    let (_base, sig_bytes) = multibase::decode(proof_value)
        .map_err(|e| anyhow!("decoding proofValue: {e}"))?;
    let sig = Signature::from_slice(&sig_bytes).map_err(|e| anyhow!("signature shape: {e}"))?;

    let (_base, pk_bytes) = multibase::decode(pubkey_multibase)
        .map_err(|e| anyhow!("decoding pubkey: {e}"))?;
    // Strip multicodec prefix if present (0xed 0x01 = Ed25519).
    let key_bytes: &[u8] = if pk_bytes.len() == 34 && pk_bytes[0] == 0xed && pk_bytes[1] == 0x01 {
        &pk_bytes[2..]
    } else {
        &pk_bytes
    };
    let key_arr: [u8; 32] = key_bytes
        .try_into()
        .map_err(|_| anyhow!("Ed25519 public key must be 32 bytes"))?;
    let vk = VerifyingKey::from_bytes(&key_arr).map_err(|e| anyhow!("pubkey: {e}"))?;

    // Signature is over the canonical TOML manifest with the [skill.signature] table removed.
    // For v0.1 we approximate canonicalization by stripping the [skill.signature] section
    // textually. A future revision MAY adopt JCS over the JSON projection.
    let canon = strip_signature_section(raw_toml);
    vk.verify(canon.as_bytes(), &sig).map_err(|e| anyhow!("verification: {e}"))?;

    Ok(())
}

fn strip_signature_section(toml_str: &str) -> String {
    let mut out = String::with_capacity(toml_str.len());
    let mut in_sig = false;
    for line in toml_str.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            in_sig = trimmed.starts_with("[skill.signature");
        }
        if !in_sig {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}
