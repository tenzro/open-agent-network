// oan-mesh-prover — PDP-v1 reference demo for TNIP-003 OAN Mesh §4.5.
// SPDX-License-Identifier: Apache-2.0

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

const DEFAULT_CHUNK_SIZE: usize = 4096;

#[derive(Parser, Debug)]
#[command(name = "oan-mesh-prover")]
#[command(about = "PDP-v1 reference demo for OAN Mesh.", long_about = None)]
struct Args {
    #[command(subcommand)]
    cmd: Cmd,

    /// Override chunk size in bytes (default 4096).
    #[arg(long, global = true)]
    chunk_size: Option<usize>,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Build a Merkle tree over the file and print the root.
    Commit { file: PathBuf },

    /// Produce a chunk + Merkle proof for `chunk` index.
    Challenge {
        file: PathBuf,
        #[arg(long)]
        chunk: usize,
    },

    /// Verify a previously-produced (chunk, proof) against a committed root.
    Verify {
        #[arg(long)]
        root: String,
        #[arg(long)]
        chunk: usize,
        #[arg(long)]
        total: usize,
        /// Hex-encoded chunk bytes file.
        #[arg(long)]
        bytes: PathBuf,
        /// Hex-encoded proof file (one sibling per line, hex).
        #[arg(long)]
        proof: PathBuf,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();
    let chunk_size = args.chunk_size.unwrap_or(DEFAULT_CHUNK_SIZE);

    match &args.cmd {
        Cmd::Commit { file } => {
            let data = fs::read(file).with_context(|| format!("reading {}", file.display()))?;
            let chunks = chunk_data(&data, chunk_size);
            let leaves: Vec<[u8; 32]> = chunks.iter().map(|c| hash_leaf(c)).collect();
            let root = merkle_root(&leaves);
            println!("root\t{}", hex::encode(root));
            println!("chunks\t{}", leaves.len());
            println!("chunk_size\t{}", chunk_size);
        }
        Cmd::Challenge { file, chunk } => {
            let data = fs::read(file).with_context(|| format!("reading {}", file.display()))?;
            let chunks = chunk_data(&data, chunk_size);
            if *chunk >= chunks.len() {
                bail!(
                    "chunk index {chunk} out of range (have {} chunks)",
                    chunks.len()
                );
            }
            let leaves: Vec<[u8; 32]> = chunks.iter().map(|c| hash_leaf(c)).collect();
            let proof = merkle_proof(&leaves, *chunk);
            println!("chunk_bytes_hex\t{}", hex::encode(&chunks[*chunk]));
            println!("chunk_size\t{}", chunks[*chunk].len());
            println!("total\t{}", chunks.len());
            for sibling in &proof {
                println!("proof\t{}", hex::encode(sibling));
            }
        }
        Cmd::Verify {
            root,
            chunk,
            total,
            bytes,
            proof,
        } => {
            let root_bytes = hex::decode(root.trim()).context("decoding root hex")?;
            if root_bytes.len() != 32 {
                bail!("root must be 32 bytes");
            }
            let mut root_arr = [0u8; 32];
            root_arr.copy_from_slice(&root_bytes);

            let chunk_bytes = {
                let raw = fs::read_to_string(bytes).with_context(|| format!("reading {}", bytes.display()))?;
                hex::decode(raw.trim()).context("decoding chunk bytes hex")?
            };
            let proof_lines = fs::read_to_string(proof)
                .with_context(|| format!("reading {}", proof.display()))?;
            let proof_bytes: Vec<[u8; 32]> = proof_lines
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| {
                    let v = hex::decode(l.trim()).expect("invalid hex in proof");
                    let mut arr = [0u8; 32];
                    arr.copy_from_slice(&v);
                    arr
                })
                .collect();

            let leaf = hash_leaf(&chunk_bytes);
            let ok = verify_proof(&leaf, *chunk, *total, &proof_bytes, &root_arr);
            if ok {
                println!("VERIFIED");
            } else {
                println!("FAILED");
                std::process::exit(1);
            }
        }
    }

    Ok(())
}

fn chunk_data(data: &[u8], chunk_size: usize) -> Vec<Vec<u8>> {
    if data.is_empty() {
        return vec![Vec::new()];
    }
    data.chunks(chunk_size).map(|c| c.to_vec()).collect()
}

fn hash_leaf(chunk: &[u8]) -> [u8; 32] {
    // Domain separation: leaf prefix 0x00.
    let mut h = Sha256::new();
    h.update([0x00]);
    h.update(chunk);
    h.finalize().into()
}

fn hash_node(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update([0x01]);
    h.update(left);
    h.update(right);
    h.finalize().into()
}

fn merkle_root(leaves: &[[u8; 32]]) -> [u8; 32] {
    if leaves.is_empty() {
        return [0u8; 32];
    }
    let mut layer: Vec<[u8; 32]> = leaves.to_vec();
    while layer.len() > 1 {
        let mut next: Vec<[u8; 32]> = Vec::with_capacity((layer.len() + 1) / 2);
        let mut i = 0;
        while i < layer.len() {
            let left = layer[i];
            let right = if i + 1 < layer.len() {
                layer[i + 1]
            } else {
                layer[i]
            };
            next.push(hash_node(&left, &right));
            i += 2;
        }
        layer = next;
    }
    layer[0]
}

fn merkle_proof(leaves: &[[u8; 32]], index: usize) -> Vec<[u8; 32]> {
    let mut proof = Vec::new();
    let mut idx = index;
    let mut layer = leaves.to_vec();
    while layer.len() > 1 {
        let sibling_idx = if idx % 2 == 0 {
            (idx + 1).min(layer.len() - 1)
        } else {
            idx - 1
        };
        proof.push(layer[sibling_idx]);

        let mut next: Vec<[u8; 32]> = Vec::with_capacity((layer.len() + 1) / 2);
        let mut i = 0;
        while i < layer.len() {
            let left = layer[i];
            let right = if i + 1 < layer.len() {
                layer[i + 1]
            } else {
                layer[i]
            };
            next.push(hash_node(&left, &right));
            i += 2;
        }
        layer = next;
        idx /= 2;
    }
    proof
}

fn verify_proof(
    leaf: &[u8; 32],
    index: usize,
    total: usize,
    proof: &[[u8; 32]],
    root: &[u8; 32],
) -> bool {
    let mut h = *leaf;
    let mut idx = index;
    let mut layer_size = total;
    for sibling in proof {
        let sibling_idx = if idx % 2 == 0 {
            (idx + 1).min(layer_size - 1)
        } else {
            idx - 1
        };
        let (left, right) = if sibling_idx > idx {
            (h, *sibling)
        } else {
            (*sibling, h)
        };
        h = hash_node(&left, &right);
        idx /= 2;
        layer_size = (layer_size + 1) / 2;
    }
    &h == root
}
