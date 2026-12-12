# 35. The `contextgraph/1.0` text closes at a release tag

- Status: accepted
- Date: 2026-12-12
- Extends the freeze recorded in [GOVERNANCE.md](../../GOVERNANCE.md) and
  the stability promise in [`docs/stability.md`](../stability.md). Repository
  and spec policy; no wire change.

## Context

The `contextgraph/1.0` wire contract froze on 2026-08-11. The freeze promised
that the protocol would only grow additively. It did not fix the text.
Normative requirements kept landing in `SPEC.md` under the same `1.0` label
after that date, each one additive and each one correct under the
additive-only rule. The `file` provenance `range` grammar (F17) is one.

That leaves "conformant to `contextgraph/1.0`" without one meaning. A provider
that passed the suite in September and one that passes it today were held to
different requirement tables, and nothing in the version string tells them
apart. A standard that a third party can implement and cite needs one fixed
text per version.

## Decision

1. **The normative text of `contextgraph/1.0` is closed at the tag
   `contextgraph-v2.1.0`.** The standard is `SPEC.md`,
   `schema/contextgraph-envelope.schema.json`,
   `schema/contextgraph-lifecycle-record.schema.json` and
   `schema/reference-vectors.ndjson` as they stand at that tag. GitHub serves
   each file at that tag for as long as the tag exists, and
   [PUBLISHING.md](../../PUBLISHING.md) forbids moving or deleting a
   `contextgraph-v*` tag after its release.
2. **After the tag, the `1.0` text takes editorial changes only.** Editorial
   means a typo, a broken link, a clearer sentence in informative prose, or a
   new informative example. Anything `SPEC.md` calls normative is not
   editorial: a wire shape, a requirement table row, the version rule, or a
   counting or format grammar.
3. **Every later normative change to the `1.0` core goes into
   `contextgraph/1.1`,** additive changes included. `1.1` is written as a
   draft and carries the version string `contextgraph/1.1-draft` until it
   freezes in turn. It belongs to the `contextgraph/1` family, so §3.1 and §13
   already make it interoperate with `1.0`. Two paths stay as they were: a
   change that deletes or redefines a field still needs `contextgraph/2`
   (§13 U4), and the lifecycle record keeps its own `lifecycle/1.x`
   versioning (§13).
4. **The version a peer sends names the text it implements.**
   `PROTOCOL_VERSION` stays `contextgraph/1.0` until `1.1` freezes, and the
   released crates implement the `1.0` text only. A build that implements a
   `1.1` draft requirement sends `contextgraph/1.1-draft` in its handshake.
5. **Conformance checks may still get stricter** when they enforce a
   requirement the `1.0` text already states, as GOVERNANCE.md allows. A check
   that enforces a new requirement belongs to `1.1`.
6. **The crate train and the protocol text stay separate axes.** Crate `2.1.0`
   is the release that carries the closed text. Later crate releases in `2.x`
   keep speaking `contextgraph/1.0` on the wire.

## Consequences

- "Conformant to `contextgraph/1.0`" names one requirement table, the one at
  `contextgraph-v2.1.0`.
- The schemas at `/schema/v1/` on contextgraphprotocol.org follow `main` and
  belong to the whole `contextgraph/1` family. A reader who needs the frozen
  `1.0` schema byte for byte reads it at the tag.
- The first normative change after this ADR has to open the `1.1` draft.
  Where that draft lives in the tree is decided then, by the change that needs
  it.
- No CI job enforces the closed text. Review does, under GOVERNANCE.md's
  change process.
