# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Developers who write software for the financial industry and financial
clients. Two situations on the docs:

- Evaluator: first visit, deciding whether the library can turn their
  clients' brokerage statements into usable data and what the output
  looks like before installing anything.
- Integrator: back for lookup — the 35 extractor targets and their
  output fields, status-code semantics, install lines per language,
  vector-based behavior guarantees.

## Product Purpose

statementkit parses brokerage statement content (Interactive Brokers
activity-statement CSV exports and FLEX XML exports) into actionable
knowledge and numbers for upper applications. The docs site teaches the
concepts (session model, target selection, field conventions), guides
first install per language, catalogs every extractor with real example
output, and links out to signature-level reference docs per ecosystem.
Success: a fintech developer understands the model, trusts the
correctness discipline, and gets to a parsed report quickly.

## Positioning

One pure Rust core behind one stable C ABI; every language binding is a
thin shell that re-implements nothing, and all bindings run the same
shared ground-truth vectors — behavioral difference between bindings is
a bug by definition, and machine-checkable. Financial-grade numeric
discipline: decimal money, signed amounts, ISO dates/currency codes,
traceability passthrough, non-finite rejection. No network I/O, no
credentials, no telemetry — checkable in a network namespace; the
library has never seen a real statement and ships none.

## Operating Context

Docs are an mdBook 0.5 site (docs/src → docs/book) deployed to GitHub
Pages from CI. Readers arrive from GitHub README, crates.io/PyPI/npm/
Maven Central/pkg.go.dev listings, and search engines. Code examples are
excerpted from the shared synthetic vectors in tests/vectors/ — real
library output over synthetic fixtures.

## Capabilities and Constraints

- Docs redesign must ship inside mdBook 0.5 (user-confirmed):
  additional-css / additional-js, .hbs partials (index/head/header),
  highlight theme overrides, fonts; no arbitrary page templates, no
  Node toolchain, no runtime data fetching.
- Search is mdBook's built-in elasticlunr; navigation is SUMMARY.md.
- Content voice: concise, factual, synthetic-only. Account numbers are
  relabeled UXXXXXXX/UYYYYYYY in examples.
- Public APIs are semver; the API is 0.x with additive changes; C ABI
  discriminants are contractual.
- The name "statementkit" never contains "IBKR" or "Interactive
  Brokers"; the library parses content handed to it and does no I/O.

## Brand Commitments

- License Apache-2.0; every public surface carries: "Independent tool.
  Not affiliated with or endorsed by Interactive Brokers LLC."
- No advice; never "you should".
- User-stated durable visual constraints (from prior work on this and
  sibling projects): clean restrained sans-serif, serif display faces
  rejected; warm-paper ground with cool/neutral inks; red reserved for
  errors; self-hosted fonts (no CDN reliance).
- Incumbent docs theme "Ledger" (docs/ledger.css): warm-gray paper,
  teal/olive accents, ledger rules. Superseded by the docs redesign
  (Dec 2026 round): direction chosen = The Category Standard, played
  straight, with Bun's docs (bun.sh/docs) as the named craft bar —
  two-row chrome, white ground, hairline rules, accent disciplined to
  active states only, light code panels, typographic inline code.

## Evidence on Hand

- docs/src: index (at-a-glance facts, layout map), quickstart (install
  per language), extractors.md — 35 targets each with purpose, statement
  cadence, and real excerpted JSON output; architecture (core→ABI→
  bindings diagram, status-code table, session lifecycle); vectors.md
  (drill commands); per-language pages; references table.
- tests/vectors/ and tests/fixtures/: synthetic ground truth behind
  every example. Absences future work must not fabricate: real
  statements, customers, benchmarks, usage stats, pricing,
  testimonials.

## Product Principles

1. One truth: logic lives in the Rust core once; vectors decide any
   disagreement, including between docs and bindings.
2. Money is exact: decimal, signed, per-currency; never binary float,
   never non-finite.
3. Prove, don't claim: every rule is grounded in a documented
   statement-export characteristic and pinned by a synthetic vector;
   docs show actual vector output, not invented samples.
4. Privacy is a feature: no I/O, no credentials, synthetic-only
   fixtures — and it is checkable.
5. Docs cover concepts and guides; signature-level reference lives in
   each ecosystem's native docs.
