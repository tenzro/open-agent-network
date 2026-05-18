# Governance

The Open Agent Network is a vendor-neutral specification family stewarded by **Tenzro Foundation**, a non-profit. This document describes how decisions get made.

## Principles

1. **The standards are standards, not a product.** Decisions favor longevity, neutrality, and implementer breadth over short-term feature velocity for any single implementation, including the Foundation's own reference implementation.
2. **Implementations vote with code.** A proposal that has two independent implementations carries more weight than a proposal with none. Spec changes that no one is willing to implement do not advance.
3. **No tokens, no airdrops, no foundation-as-token-vehicle.** The standards and the reference implementation are permissive open source. Foundation funding comes from membership dues, sponsorships, and donations, never from token issuance.
4. **Apache-2.0 throughout.** No relicensing without unanimous editor approval and a 90-day public comment window.

## Roles

### Steward
**Tenzro Foundation** is the non-profit steward. The Foundation:

- Holds the canonical copy of the specifications at the standards repository and of the reference codebase at the Tenzro Network repository
- Convenes editors and contributors
- Coordinates publication, IETF/W3C filings, and conformance test suites
- Operates as a coordinating body, not an authority — has no veto over specifications

The Foundation's role is to keep the lights on, run the community, and maintain the publishing surfaces. It does not author normative spec text by fiat.

### Members
Organizations that meet the Foundation's membership criteria are listed as members. Membership confers governance participation (e.g., board observer seats, voting on Foundation operational matters) but **does not** confer special weight on specification decisions — those follow editor consensus regardless of member status. The member roster is published separately and updated as membership changes.

### Editors
Editors are individuals (not organizations) who maintain specific specifications. The initial editor pool is set by the Foundation at protocol launch. New editors are added by:

1. Authoring or substantially contributing to a spec for at least 6 months
2. Approval by majority of existing editors
3. Public announcement with 14-day objection window

Editors:

- Have commit access to the spec they edit
- Are responsible for proposal review, conflict resolution, and version cuts
- Recuse themselves on changes that materially advantage a single implementation they represent, including the Foundation's reference implementation

### Implementers
Anyone who ships a conformant implementation is an implementer. Implementers:

- Get a listing in `implementations/` (subject to editor review of conformance)
- Get nominated for editorship after sustained spec contributions
- Carry consultative weight in spec discussions proportional to deployment scale and conformance coverage

### Contributors
Anyone who files an issue, opens a pull request, or participates in discussion is a contributor. No formal status required. Contributions follow [CONTRIBUTING.md](CONTRIBUTING.md). The substantive-contributor roster is maintained in [CONTRIBUTORS.md](CONTRIBUTORS.md).

## Decision process

### Editorial changes (typo fixes, clarifications, minor reorganization)
- Pull request, single editor approval, 7-day silent merge window.

### Substantive changes (new feature, breaking change, semantic shift)
- Pull request opened against `main`
- Editor of the affected spec assigns a "Specification Editor's Review"
- 14-day public comment window
- At least one implementation must commit to implementing the change
- Approval requires consensus (not unanimity) of editors of the affected spec
- Breaking changes additionally require approval of editors of any spec that depends on the affected spec

### New specifications
- Author writes a spec in the canonical RFC-style format under `spec/`
- Foundation and at least two editors review for fit with the family's principles
- Public review period of 30 days
- Specification accepted by editor consensus

### Disputes
If editors cannot reach consensus:
1. Foundation facilitates a 30-day mediation period
2. If still unresolved, the proposal is withdrawn and may be reintroduced after 90 days with material new evidence
3. The Foundation does not break ties by fiat — unresolved disputes default to the status quo

## Conflict of interest

Editors who substantially benefit from a specific implementation MUST disclose the relationship and recuse themselves from changes that materially advantage their implementation.

The Foundation explicitly does NOT participate as an editor on any specification. The Foundation facilitates; editors decide. This separation is structural — Foundation staff and contractors may contribute to specifications as individual contributors, but their Foundation role grants no editorial authority.

## IPR policy

The standards family follows the **IETF Trust Note Well** model:

- Contributions are submitted under the Apache-2.0 license
- Contributors warrant they have the rights to grant the license
- No royalty-bearing patent claims are accepted; patents implicated by the standards MUST be licensed under royalty-free terms or the spec is changed to avoid them
- This model permits later promotion of any spec to an IETF or W3C track without IPR re-litigation

## Standards-body track

The standards are designed for promotion to neutral standards bodies. The Foundation intends to file Internet-Drafts at IETF (DNSOP, HTTPbis, and a possible new BoF for the agent-web layer) and to engage W3C (Verifiable Credentials WG, CCG) for the identity and authority specs. The track:

- Internet-Drafts are authored alongside the specs and submitted via Independent Submission as a starting point
- Working-group adoption is sought once the relevant spec reaches Stable status
- Promotion to an external standards body does not change the Foundation's role as steward of the reference implementation

## Updating this document

This document follows the same change process as a substantive specification change. Changes to this document MUST be announced at least 30 days before merging.
