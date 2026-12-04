# Changelog

All notable changes to the graphlava crates. The project follows [Semantic Versioning](https://semver.org); until 1.0, minor versions may break the API, and until the [format freeze](tg.md/18-roadmap.md) any version may change the file format.

## 0.1.0-alpha.4 (2026-12-04)

Fourth pre-release. The engine, the C FFI and the file format are unchanged from 0.1.0-alpha.3: files written by 0.1.0-alpha.2 and 0.1.0-alpha.3 open in this version. The file format is still not frozen.

- Python and Node.js packages are published from the `v*` tag by `.github/workflows/publish.yml`. 0.1.0-alpha.3 went to npm by hand; this release goes to npm from CI, with provenance.
- Dependencies: md-5, sha1 and sha2 0.11, roaring 0.12, clap 4.6.10. redb stays at 4.6.0 and the MSRV stays at Rust 1.90.
- Swift: a sample iOS host app with a share extension (`bindings/swift/HostApp`), tested on the simulator in CI.

## 0.1.0-alpha.3 (2026-12-01)

Third pre-release. The engine, the C FFI and the file format are unchanged from 0.1.0-alpha.2: files written by 0.1.0-alpha.2 open in this version. The file format is still not frozen.

### Python and Node.js packages

- First release of the Python package [`graphlava`](https://pypi.org/project/graphlava/) on PyPI: abi3 wheels for CPython 3.10+ and free-threaded wheels for CPython 3.14t, on Linux x86_64/aarch64 (manylinux and musllinux), macOS arm64/x86_64 and Windows x86_64. Install with `pip install --pre graphlava`.
- First release of the Node.js package [`@graphlava/node`](https://www.npmjs.com/package/@graphlava/node) on npm: prebuilt N-API addons for Linux x64/arm64 (glibc) and x64 (musl), macOS arm64/x64 and Windows x64, Node 20 or newer. Pre-releases use the `alpha` dist-tag: `npm install @graphlava/node@alpha`.
- Both are built, tested on every target and published from the `v*` tag by `.github/workflows/publish.yml`, with npm provenance.

## 0.1.0-alpha.2 (2026-11-30)

Second pre-release of `graphlava`, `graphlava-ffi` and `graphlava-cli`. **Files written by 0.1.0-alpha.1 do not open**, and the file format is still not frozen.

### Engine: redb 4.6.0, Rust 1.90

- The storage engine moves from redb 2.6.4 to redb 4.6.0, before the format freeze. **Files written by 0.1.0-alpha.1 are not compatible and must be regenerated.**
- On 10M statements the relaxed mix p99 drops from 613 µs to 166 µs, a file takes 257 bytes per statement instead of 411, and 16 readers do about 308k reads/s instead of 175k. Sync commits are unchanged (fsync-bound, p99 about 9 ms).
- Repair after an unclean kill is faster at 100M statements (75-105 s instead of 105-221 s); with quick repair, open takes about 9 ms at any size.
- **The minimum supported Rust version is now 1.90** (it was 1.87), for every crate including `graphlava-node`.
- A file refused for an unknown format version or feature flag is still left unmodified: the check now runs on a read-only view before the writable open.

### graphlava-ffi

- Fixed a race in `graphlava_resume`: a read that waited for resume could have its fresh snapshot ended at once ("the snapshot of this handle was ended by graphlava_suspend").
- `CREATE_HEDGE` and `DECLARE_HEDGE_TYPE` reject a role count near `u64::MAX` instead of overflowing the length check (found by the `ffi_calls` fuzz target).

## 0.1.0-alpha.1 (2026-11-24)

First public pre-release of `graphlava`, `graphlava-ffi` and `graphlava-cli`. **The file format is not frozen:** a later release may not open files written by this one. Do not keep data you cannot regenerate.

### graphlava

- Store: 64-bit term IDs with order-preserving inline literals, a dictionary with reclamation, statements with stable IDs that survive updates, inline literal properties, promotion on annotation, cascade delete, `multi` and `functional` predicates.
- Transactions: one owner process, snapshot reads, `sync`/`ordered`/`relaxed` durability with group commit, one-shot write requests, interactive transactions with a 100 ms limit, quick repair (default on iOS and Android).
- Named and nested graphs: home-graph membership, extra memberships, transitive `GRAPH` and direct `GRAPH!` scope, DAG nesting, graph drop.
- Hyperedges: typed records with roles, incidence index, virtual role triples, literal attributes, role promotion, delete guard.
- SPARQL 1.2 query and update (reifiers as statement IDs, triple terms, `SERVICE <meta:datalog>`); W3C SPARQL 1.1 suites pass in standard mode with documented skips.
- Datalog: Nemo-compatible syntax, stratified negation and aggregation, magic sets, semi-naive evaluation, `@assert`.
- Planner: statistics, index nested-loop joins, Leapfrog Triejoin for cyclic patterns, bidirectional path search, plan cache with drift invalidation.

### graphlava-ffi

- C API with status codes, checked handles, 1024-row ID batches with on-demand decoding, interactive transactions, core reads, suspend/resume and an iOS extension journal; header generated with cbindgen (ABI version 1).

### graphlava-cli

- The `graphlava` command: query and update, Datalog, import and export of Turtle, N-Triples, N-Quads and TriG (RDF 1.2), an interactive shell, and admin commands.
