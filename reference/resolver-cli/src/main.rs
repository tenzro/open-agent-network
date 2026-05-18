// oan-resolver — reference CLI for TNIP-001 OAN Resolver.
// SPDX-License-Identifier: Apache-2.0

use anyhow::{anyhow, bail, Context, Result};
use clap::Parser;
use serde_json::Value as JsonValue;
use std::process::ExitCode;
use std::time::Duration;

const DEFAULT_SCHEMA: &str = include_str!(
    "../../../spec/wire/agent-card.schema.json"
);

#[derive(Parser, Debug)]
#[command(name = "oan-resolver")]
#[command(about = "Resolve a DID to an AgentCard per TNIP-001 OAN Resolver.", long_about = None)]
struct Args {
    /// DID to resolve.
    did: String,

    /// Registry base URL for did:tf resolution.
    #[arg(long)]
    registry: Option<String>,

    /// Previously-observed version of this AgentCard, for monotonicity check.
    #[arg(long)]
    prev: Option<u64>,

    /// Skip signature verification (NOT recommended; for offline inspection).
    #[arg(long)]
    no_verify: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(&args) {
        Ok(card) => {
            println!("{}", serde_json::to_string_pretty(&card).unwrap());
            ExitCode::from(0)
        }
        Err(e) => {
            eprintln!("RESOLVER ERROR: {e:#}");
            ExitCode::from(classify_error(&e.to_string()))
        }
    }
}

fn classify_error(msg: &str) -> u8 {
    let lower = msg.to_lowercase();
    if lower.contains("did syntax") || lower.contains("unsupported did method") {
        1
    } else if lower.contains("fetch") || lower.contains("http") || lower.contains("network") {
        2
    } else if lower.contains("schema") || lower.contains("validation") {
        3
    } else if lower.contains("signature") || lower.contains("verify") {
        4
    } else if lower.contains("expired") || lower.contains("rollback") || lower.contains("monotonic") {
        5
    } else {
        2
    }
}

fn run(args: &Args) -> Result<JsonValue> {
    let did = parse_did(&args.did)?;
    let card = match did.method.as_str() {
        "web" => fetch_did_web(&did)?,
        "tf" => {
            let reg = args
                .registry
                .as_deref()
                .ok_or_else(|| anyhow!("--registry required for did:tf resolution"))?;
            fetch_from_registry(reg, &args.did)?
        }
        "key" => bail!("did:key resolution stub not implemented in v0.1"),
        other => bail!("unsupported DID method: {other}"),
    };

    validate_schema(&card)?;
    check_freshness(&card, args.prev)?;

    if !args.no_verify {
        verify_signature(&card)?;
    }

    Ok(card)
}

#[derive(Debug)]
struct Did {
    method: String,
    method_specific_id: String,
}

fn parse_did(s: &str) -> Result<Did> {
    let parts: Vec<&str> = s.splitn(3, ':').collect();
    if parts.len() < 3 || parts[0] != "did" {
        bail!("did syntax: expected did:<method>:<id>");
    }
    Ok(Did {
        method: parts[1].to_string(),
        method_specific_id: parts[2].to_string(),
    })
}

fn fetch_did_web(did: &Did) -> Result<JsonValue> {
    // did:web:<host>[:port][:path...]  → https://<host>[:port]/[path/]
    // Fall back to /.well-known/did.json or /.well-known/tn/agent-card.json
    let mut id = did.method_specific_id.clone();
    let percent_decoded = id.replace("%3A", ":");
    id = percent_decoded;

    let mut segments: Vec<String> = id.split(':').map(String::from).collect();
    let host = segments.remove(0);
    let path = if segments.is_empty() {
        "/.well-known/tn/agent-card.json".to_string()
    } else {
        format!("/{}/tn/agent-card.json", segments.join("/"))
    };
    let url = format!("https://{host}{path}");
    fetch_url(&url)
}

fn fetch_from_registry(registry: &str, did: &str) -> Result<JsonValue> {
    let url = format!(
        "{}/agent-cards/{}",
        registry.trim_end_matches('/'),
        urlencoding(did)
    );
    fetch_url(&url)
}

fn urlencoding(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{:02X}", b),
        })
        .collect()
}

fn fetch_url(url: &str) -> Result<JsonValue> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .context("building HTTP client")?;
    let resp = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .with_context(|| format!("fetch {url}"))?;
    if !resp.status().is_success() {
        bail!("fetch failed: {} -> {}", url, resp.status());
    }
    let body: JsonValue = resp.json().context("parsing JSON")?;
    Ok(body)
}

fn validate_schema(card: &JsonValue) -> Result<()> {
    let schema_json: JsonValue = serde_json::from_str(DEFAULT_SCHEMA)
        .context("parsing embedded schema")?;
    let compiled = jsonschema::JSONSchema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .compile(&schema_json)
        .map_err(|e| anyhow!("compiling schema: {e}"))?;
    if let Err(errors) = compiled.validate(card) {
        let msgs: Vec<String> = errors.map(|e| format!("{e}")).collect();
        bail!("schema validation: {}", msgs.join("; "));
    }
    Ok(())
}

fn check_freshness(card: &JsonValue, prev_version: Option<u64>) -> Result<()> {
    if let Some(expires) = card.get("expires_at").and_then(|v| v.as_str()) {
        let now = chrono_now();
        if expires < now.as_str() {
            bail!("expired: card expired at {expires}, now {now}");
        }
    }
    if let Some(prev) = prev_version {
        let cur = card
            .get("version")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| anyhow!("card.version missing"))?;
        if cur < prev {
            bail!(
                "monotonic rollback: card version {cur} < previously-observed {prev}"
            );
        }
    }
    Ok(())
}

fn chrono_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    // Coarse ISO-8601-like; sufficient for lexicographic comparison against RFC 3339 timestamps
    // produced by canonical signers.
    let (y, mo, d, h, mi, s) = epoch_to_ymdhms(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn epoch_to_ymdhms(mut secs: u64) -> (i32, u32, u32, u32, u32, u32) {
    // Minimal pure-Rust UTC conversion to avoid pulling in chrono. Civil-from-days algorithm
    // by Howard Hinnant (public domain).
    let s = secs % 86_400;
    secs /= 86_400;
    let h = (s / 3600) as u32;
    let mi = ((s % 3600) / 60) as u32;
    let sec = (s % 60) as u32;
    let z = secs as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let yy = (y + (if m <= 2 { 1 } else { 0 })) as i32;
    (yy, m, d, h, mi, sec)
}

fn verify_signature(card: &JsonValue) -> Result<()> {
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};

    let sig_obj = card
        .get("signature")
        .ok_or_else(|| anyhow!("signature missing"))?;
    let proof_value = sig_obj
        .get("proofValue")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("signature.proofValue required"))?;
    let vm_id = sig_obj
        .get("verificationMethod")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("signature.verificationMethod required"))?;

    // Find the verification method.
    let methods = card
        .get("verification_methods")
        .and_then(|v| v.as_array())
        .ok_or_else(|| anyhow!("verification_methods missing"))?;
    let vm = methods
        .iter()
        .find(|m| m.get("id").and_then(|v| v.as_str()) == Some(vm_id))
        .ok_or_else(|| anyhow!("verificationMethod {vm_id} not in verification_methods"))?;

    let pk_multibase = vm
        .get("publicKeyMultibase")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("publicKeyMultibase required for v0.1 verifier"))?;

    let (_b, sig_bytes) = multibase::decode(proof_value)
        .map_err(|e| anyhow!("decoding proofValue: {e}"))?;
    let sig = Signature::from_slice(&sig_bytes).map_err(|e| anyhow!("signature shape: {e}"))?;

    let (_b, pk_bytes) = multibase::decode(pk_multibase)
        .map_err(|e| anyhow!("decoding pubkey: {e}"))?;
    let key_bytes: &[u8] = if pk_bytes.len() == 34 && pk_bytes[0] == 0xed && pk_bytes[1] == 0x01 {
        &pk_bytes[2..]
    } else {
        &pk_bytes
    };
    let key_arr: [u8; 32] = key_bytes
        .try_into()
        .map_err(|_| anyhow!("Ed25519 public key must be 32 bytes"))?;
    let vk = VerifyingKey::from_bytes(&key_arr).map_err(|e| anyhow!("pubkey: {e}"))?;

    // JCS canonicalization of the card with `signature` removed.
    let mut card_cloned = card.clone();
    if let Some(obj) = card_cloned.as_object_mut() {
        obj.remove("signature");
    }
    let canon = jcs_serialize(&card_cloned)?;
    vk.verify(canon.as_bytes(), &sig).map_err(|e| anyhow!("verify: {e}"))?;

    Ok(())
}

// Minimal JSON Canonicalization Scheme (RFC 8785) implementation: sort object keys
// lexicographically, no whitespace, ECMAScript number formatting (we serialize numbers as-is —
// canonicalization of edge-case floats is left to a future revision).
fn jcs_serialize(v: &JsonValue) -> Result<String> {
    let mut out = String::new();
    jcs_write(v, &mut out)?;
    Ok(out)
}

fn jcs_write(v: &JsonValue, out: &mut String) -> Result<()> {
    match v {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonValue::Number(n) => out.push_str(&n.to_string()),
        JsonValue::String(s) => {
            out.push_str(&serde_json::to_string(s)?);
        }
        JsonValue::Array(arr) => {
            out.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                jcs_write(item, out)?;
            }
            out.push(']');
        }
        JsonValue::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k)?);
                out.push(':');
                jcs_write(&map[*k], out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}
