# History

The Open Agent Network (TNIP-001..TNIP-022) consolidates work that originated in independent lines of specification during 2025–2026. This document records the contributor lineage of each tier. The git history of this repository is the canonical per-commit record.

## Substrate and composition (TNIP-001..TNIP-011)

**Ipnops** provided the initial contribution.

## Identity (TNIP-012..TNIP-022)

**Praecise** provided the initial contribution. The identity tier was previously identified as PDIS (Praecise Decentralized Identity Standard) before consolidation into the TNIP namespace.

## Reference implementation

The reference implementation — Tenzro Network — was built in parallel by contributors including **Tenzro Labs** and others. It is open-source under Apache-2.0 and stewarded by the Foundation alongside the specifications.

## Unification under the Foundation

In 2026, Tenzro Foundation took stewardship of the unified standards family and the reference implementation. From that point forward:

- The TNIP-NNN numbering is the only normative spec family. The identifier is stable across the Status flow (Draft → Review → Last Call → Final → Deprecated) — `TNIP-NNN` refers to the same document regardless of stage.
- The Foundation operates as a non-profit; commercial contributors (including those listed in [CONTRIBUTORS.md](CONTRIBUTORS.md)) participate on equal footing with individual contributors.
- Prior origin-line identifiers are retired. There is no compatibility shim and no parser support for retired identifiers in the reference implementation.

For per-commit credit, see the git log of this repository and of [Tenzro Network](https://github.com/tenzro/tenzro-network).
