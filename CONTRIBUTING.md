# Contributing to OAN

The Open Agent Network welcomes contributions. This guide covers what kinds of contributions are accepted and how to make them.

## Quick start

```
git clone <this repo>
cd open-agent-network
# Read papers/open-agent-network.md to understand the vision
# Read spec/00-overview.md to understand the architecture
# Find an open issue or propose a new one
```

## What we accept

| Contribution | Process | Approval |
|---|---|---|
| Typo fixes, clarifications | Pull request | One editor, 7 days |
| New examples, integrations docs | Pull request | One editor, 7 days |
| Specification clarifications | Pull request | Affected-spec editor, 14 days |
| New conformance test vectors | Pull request | One editor, 14 days |
| New implementation listing | Pull request to `implementations/` | One editor, 14 days, must include conformance evidence |
| Breaking specification changes | Issue + RFC pull request | Editor consensus + 30-day comment + at least one implementer commitment |
| New specifications | Issue first, then PR | See [GOVERNANCE.md](GOVERNANCE.md) |

## What we don't accept

- Vendor-specific features that benefit a single implementation. OAN specs MUST be implementable by at least two independent ecosystems.
- License changes from Apache-2.0.
- Token / airdrop / fundraising mechanics. OAN is a standard, not a product.
- Trademark assertions over "OAN" or "Open Agent Network." These names are public.
- Branded names in normative spec text (e.g. specifying "MUST use Tenzro Resolver" is unacceptable; specifying "MUST use a resolver conforming to TNIP-001" is correct).

## Spec authoring conventions

All specifications follow the canonical structure:

1. **Status** — Draft | Proposed | Accepted | Deprecated
2. **Abstract** — 100-word summary
3. **Motivation** — why this primitive is needed
4. **Specification** — normative MUST/SHOULD/MAY language, RFC 2119 / RFC 8174
5. **Wire format** — JSON Schema or protobuf, with files in `spec/wire/`
6. **Security considerations** — required, no exceptions
7. **Implementation notes** — non-normative guidance for implementers
8. **References** — normative + informative

Use RFC 2119 keyword conventions (MUST, SHOULD, MAY) consistently. Capitalize them.

Use ISO 8601 dates. Use UTC.

Avoid brand-drops in normative text. Cite competing standards by their technical name (e.g. "the SVCB DNS record type per RFC 9460" not "the Cloudflare-pioneered SVCB record"). Acknowledgments belong in `papers/` and `implementations/`.

## Pull request process

1. Open an issue first for anything beyond a typo. Briefly explain motivation and proposal.
2. Wait for editor or steward feedback before authoring a long PR.
3. Submit a PR referencing the issue.
4. Address review feedback. Some feedback is normative ("you must address this"); some is consultative ("consider doing X").
5. PR merges per [GOVERNANCE.md](GOVERNANCE.md).

## Code of conduct

Be respectful, give concrete feedback, assume good faith. Disagreements are fine; ad hominem is not. Editors may close threads or restrict participants who don't follow this.

## Asking for help

- Open an issue with the `question` label
- Tag the relevant editor (see `spec/*` headers for the current editor)

## License

By submitting a contribution, you agree it is offered under the Apache License 2.0 (see [LICENSE](LICENSE)) and that you have the right to grant that license. This is identical to the IETF Trust Note Well model and permits later promotion of any OAN work to an IETF or W3C track without IPR re-litigation.
