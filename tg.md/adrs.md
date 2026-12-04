---
type: Decision
specs: ["adr:0001", "adr:0002", "adr:0003", "adr:0004", "adr:0005", "adr:0006", "adr:0007", "adr:0008", "adr:0009", "adr:0010", "adr:0011", "adr:0012", "adr:0013", "adr:0014", "adr:0015", "adr:0016", "adr:0017", "adr:0018", "adr:0019", "adr:0020", "adr:0021", "adr:0022", "adr:0023", "adr:0024", "adr:0025", "adr:0026", "adr:0027", "adr:0028", "adr:0029", "adr:0030", "adr:0031", "adr:0032", "adr:0033", "adr:0034", "adr:0035", "adr:0036", "adr:0037", "adr:0038", "adr:0039", "adr:0040", "adr:0041", "adr:0042", "adr:0043"]
---
# ADRs

One section per architecture decision record in `docs/adr/`, so lat.md sections can link a decision as `[[adrs#ADR NNNN]]`. The ADR file is the record; this is its index entry.

## ADR 0001

Record architecture decisions. Status accepted, 2026-11-24.

Full record: `docs/adr/0001-record-architecture-decisions.md`.

## ADR 0002

Use redb as the storage engine with a single owner process. Status accepted, 2026-11-24.

Full record: `docs/adr/0002-redb-single-owner-process.md`.

## ADR 0003

Scope named graphs by ID range for small graphs and partitioned tables for large ones. Status accepted, 2026-11-24.

Full record: `docs/adr/0003-graph-scoping-hybrid.md`.

## ADR 0004

One statement per (s,p,o) by default; parallel statements are per-predicate opt-in. Status accepted, 2026-11-24.

Full record: `docs/adr/0004-unique-statements-multi-opt-in.md`.

## ADR 0005

Route literal objects to inline per-node properties, with auto value indexes and no demotion. Status accepted, 2026-11-24.

Full record: `docs/adr/0005-inline-properties-routing.md`.

## ADR 0006

Deleting a statement cascades to its annotations; IDs are never reused. Status accepted, 2026-11-24.

Full record: `docs/adr/0006-cascade-delete-annotations.md`.

## ADR 0007

`GRAPH :g { P }` matches transitively by default; direct membership is explicit. Status accepted, 2026-11-24.

Full record: `docs/adr/0007-graph-scope-transitive-default.md`.

## ADR 0008

Graph nesting is a DAG with write-time cycle rejection. Status accepted, 2026-11-24.

Full record: `docs/adr/0008-graph-nesting-dag.md`.

## ADR 0009

Materialized Datalog rules are opt-in, budgeted, and stored apart from base data. Status accepted, 2026-11-24.

Full record: `docs/adr/0009-datalog-maintenance-policy.md`.

## ADR 0010

Lease ID chunks per (home graph, kind). Status accepted, 2026-11-24.

Full record: `docs/adr/0010-chunks-per-graph-and-kind.md`.

## ADR 0011

Use a 64-bit ID layout with order-preserving inline literals. Status accepted, 2026-11-24.

Full record: `docs/adr/0011-id-layout.md`.

## ADR 0012

Durability levels are defined by guarantee; `ordered` is group commit. Status accepted, 2026-11-24.

Full record: `docs/adr/0012-durability-levels-group-commit.md`.

## ADR 0013

Build order: core + Datalog IR + SPARQL 1.2 first; Cypher later. Status accepted, 2026-11-24.

Full record: `docs/adr/0013-build-order-sparql-datalog-first.md`.

## ADR 0014

SPARQL 1.2 and Datalog are both first-class surfaces; `SERVICE` embeds Datalog in SPARQL; a network service follows in v1. Status accepted, 2026-11-24.

Full record: `docs/adr/0014-sparql12-scope-and-service.md`.

## ADR 0015

Three always-on orderings (SPO, POS, OSP); the other three on demand. Status accepted, 2026-11-24.

Full record: `docs/adr/0015-three-base-orderings.md`.

## ADR 0016

Reclaim dictionary terms with a background sweep, not reference counts. Status accepted, 2026-11-24.

Full record: `docs/adr/0016-dictionary-background-sweep.md`.

## ADR 0017

Graph membership statements get IDs lazily, on annotation. Status accepted, 2026-11-24.

Full record: `docs/adr/0017-lazy-membership-ids.md`.

## ADR 0018

One portable database file format with a version and feature flags. Status accepted, 2026-11-24.

Full record: `docs/adr/0018-portable-file-format.md`.

## ADR 0019

Lean 4 model with machine-checked invariants, tied to Rust by refinement tests. Status proposed, 2026-11-24.

Full record: `docs/adr/0019-lean-model-and-refinement-testing.md`.

## ADR 0020

Benchmarks gate merges: instruction counts per PR, statistical wall-clock nightly. Status proposed, 2026-11-24.

Full record: `docs/adr/0020-benchmark-regression-gates.md`.

## ADR 0021

Inline literals use a prefix code that gives doubles 62 payload bits. Status accepted, 2026-11-24.

Full record: `docs/adr/0021-inline-literal-prefix-code.md`.

## ADR 0022

Value indexes key on an order-preserving sort key; literal predicates get an always-on node list. Status accepted, 2026-11-24.

Full record: `docs/adr/0022-value-index-sort-keys.md`.

## ADR 0023

Dictionary reclamation by snapshot mark-and-sweep; large literals are owned, not interned. Status accepted, 2026-11-24.

Full record: `docs/adr/0023-dictionary-mark-sweep-owned-literals.md`.

## ADR 0024

One statement, many graphs: inserts add memberships, drops rehome shared items, uniqueness is per store. Status accepted, 2026-11-24.

Full record: `docs/adr/0024-quad-semantics-membership.md`.

## ADR 0025

Group commit runs a whole batch in one engine write transaction. Status accepted, 2026-11-24.

Full record: `docs/adr/0025-batched-group-commit.md`.

## ADR 0026

Remote writes are one-shot requests; a typed core API sits below the query languages. Status accepted, 2026-11-24.

Full record: `docs/adr/0026-write-request-model.md`.

## ADR 0027

Index nested-loop join is the default for selective patterns; paths use a BFS kernel. Status accepted, 2026-11-24.

Full record: `docs/adr/0027-join-kernels.md`.

## ADR 0028

Functional predicates update in place; literal hyperedge roles are properties of the hyperedge. Status accepted, 2026-11-24.

Full record: `docs/adr/0028-functional-predicates-literal-roles.md`.

## ADR 0029

Recursive rules use Backward/Forward maintenance; the graph closure stores sets, not path counts. Status accepted, 2026-11-24.

Full record: `docs/adr/0029-incremental-maintenance-algorithms.md`.

## ADR 0030

Vector search is scope-aware with exact search for small scopes, RaBitQ codes and incremental list splits. Status accepted, 2026-11-24.

Full record: `docs/adr/0030-vector-index-scoped-rabitq.md`.

## ADR 0031

Project name graphlava and the https namespace. Status accepted, 2026-11-24.

Full record: `docs/adr/0031-project-name-and-namespace.md`.

## ADR 0032

One reifier per statement, aliases and unasserted statements. Status accepted, 2026-11-24.

Full record: `docs/adr/0032-one-reifier-per-statement.md`.

## ADR 0033

A 16-bit append-only language tag table. Status accepted, 2026-11-24.

Full record: `docs/adr/0033-language-tag-table.md`.

## ADR 0034

Property records spill at 256 entries or 2 KiB. Status accepted, 2026-11-24.

Full record: `docs/adr/0034-property-record-spill.md`.

## ADR 0035

Page and block sizes are chosen by measurement. Status accepted, 2026-11-24.

Full record: `docs/adr/0035-page-size-by-measurement.md`.

## ADR 0036

Deleting a statement referenced as an object is blocked unless DETACH. Status accepted, 2026-11-24.

Full record: `docs/adr/0036-delete-blocked-by-object-references.md`.

## ADR 0037

Built-in rules such as in_star are materialized in v0. Status accepted, 2026-11-24.

Full record: `docs/adr/0037-materialized-built-in-rules.md`.

## ADR 0038

SPARQL 1.2 pin, spargebra parser and the default write graph. Status accepted, 2026-11-24.

Full record: `docs/adr/0038-sparql-surface-choices.md`.

## ADR 0039

Per-node predicate summaries prune unbound-predicate patterns. Status accepted, 2026-11-24.

Full record: `docs/adr/0039-predicate-summary-for-unbound-predicates.md`.

## ADR 0040

Datalog asserts base facts with @assert and accepts ?- goals. Status accepted, 2026-11-24.

Full record: `docs/adr/0040-datalog-assert-and-goal-syntax.md`.

## ADR 0041

Missing orderings fall back; plans are invalidated at 4x drift. Status accepted, 2026-11-24.

Full record: `docs/adr/0041-planner-fallback-and-drift.md`.

## ADR 0042

Bindings: PyO3 and napi-rs over the Rust API, the C FFI for mobile. Status accepted, 2026-11-24.

Full record: `docs/adr/0042-binding-strategy.md`.

## ADR 0043

iOS extension write journal. Status accepted, 2026-11-24.

Full record: `docs/adr/0043-ios-extension-write-journal.md`.
