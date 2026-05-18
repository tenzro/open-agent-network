# oan-mesh-prover

Reference proof-of-data-possession (PDP) demo for **TNIP-003 OAN Mesh** §4.5 (`pdp-v1`).

This is a small, neutral reference implementation. It is not the canonical implementation. It demonstrates the challenge/response loop without a full storage substrate.

## What it demonstrates

- A Mesh node accepts a blob and builds a Merkle tree over fixed-size chunks.
- A challenger requests proof of possession by naming a random chunk index.
- The node returns the chunk bytes plus a Merkle inclusion proof.
- The challenger verifies the proof against the Merkle root the node committed at submission time.

This is a deliberate simplification of the TNIP-003 §4.5 PDP protocol; production protocols (Filecoin PDP, Walrus Red Stuff) are more sophisticated. The intent here is to demonstrate the wire-level shape that any conforming Mesh node MUST satisfy.

## Subcommands

```
oan-mesh-prover commit <file>                       # build Merkle tree over file, print root
oan-mesh-prover challenge <file> --chunk <idx>      # produce a chunk + Merkle proof
oan-mesh-prover verify --root <hex> --chunk <idx> --total <n> --bytes <hexfile> --proof <hexfile>
```

The chunk size is 4 KiB by default. Override via `--chunk-size`.

## Build

```
cargo build --release
```

## License

Apache-2.0.
