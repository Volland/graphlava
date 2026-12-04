---
type: Requirement
---
# Binding requirements

Index of the requirements in the open binding changes (`mobile-bindings`, `node-binding`, `python-binding`), linkable from lat.md until those changes are archived into `openspec/specs/`.

## Complete C FFI

The C FFI SHALL provide every function group in `tg.md/16-api.md#C FFI` behind a generated, versioned `graphlava.h`. Every function except `graphlava_version` SHALL return a `graphlava_status` and write its outputs through out-parameters.

Capability `mobile-bindings`; full requirement and scenarios in `openspec/changes/v1-mobile-bindings/specs/mobile-bindings/spec.md`.

## FFI misuse safety

No Rust panic and no caller misuse SHALL cause undefined behaviour across the FFI. A panic SHALL become `GRAPHLAVA_ERR_INTERNAL`, and misuse SHALL return an error status.

Capability `mobile-bindings`; full requirement and scenarios in `openspec/changes/v1-mobile-bindings/specs/mobile-bindings/spec.md`.

## Swift API

The Swift package SHALL expose `GraphLava.Database` as an `actor` with `async throws` methods mirroring the Rust API. Transactions SHALL use closure scope: `try await db.write(.sync) { txn in ...

Capability `mobile-bindings`; full requirement and scenarios in `openspec/changes/v1-mobile-bindings/specs/mobile-bindings/spec.md`.

## Kotlin API

The Kotlin library SHALL expose `org.graphlava.Database` with `suspend` functions mirroring the Rust API.

Capability `mobile-bindings`; full requirement and scenarios in `openspec/changes/v1-mobile-bindings/specs/mobile-bindings/spec.md`.

## iOS suspend and resume

On `willResignActive` or `didEnterBackground`, the Swift package SHALL call `graphlava_suspend` inside a `beginBackgroundTask` window, and it SHALL call `graphlava_resume` on return to the foreground.

Capability `mobile-bindings`; full requirement and scenarios in `openspec/changes/v1-mobile-bindings/specs/mobile-bindings/spec.md`.

## Android background and kill safety

The Kotlin library SHALL observe `ProcessLifecycleOwner`. On `ON_STOP` it SHALL flush the pending group commit and finish or abort the open write transaction.

Capability `mobile-bindings`; full requirement and scenarios in `openspec/changes/v1-mobile-bindings/specs/mobile-bindings/spec.md`.

## Mobile native packaging

The Swift package SHALL ship an XCFramework for iOS arm64, iOS simulator arm64 and x86_64, and macOS arm64 and x86_64, with a privacy manifest that declares file-timestamp API use.

Capability `mobile-bindings`; full requirement and scenarios in `openspec/changes/v1-mobile-bindings/specs/mobile-bindings/spec.md`.

## iOS extension writes

An iOS app extension SHALL NOT open the database file. `GraphLava.ExtensionClient` SHALL send write requests to the running app over XPC, or append them to a per-extension journal in the app group.

Capability `mobile-bindings`; full requirement and scenarios in `openspec/changes/v1-mobile-bindings/specs/mobile-bindings/spec.md`.

## Mobile latency

On one reference iPhone and one reference Android arm64 device, the agent-memory mix subset SHALL be measured through each binding at 1M and 10M statements with `ordered` durability.

Capability `mobile-bindings`; full requirement and scenarios in `openspec/changes/v1-mobile-bindings/specs/mobile-bindings/spec.md`.

## Node API parity

The Node package SHALL expose `Database.open`, `read`, `write`, `submit`, `sparql`, `datalog` and `admin`, the core reads (`props`, `out`, `inc`, `stmt`, `hedge`, `lookup`), and every `CoreOp` as a plain object tagged by `op`.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Event loop is never blocked

Every operation that can do I/O, wait on a commit or run a query SHALL return a Promise and SHALL run on a worker thread outside the libuv event loop.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Interactive write transactions in Node

`await db.write(durability)` SHALL return a `WriteTxn` whose methods return Promises and run in order on the writer thread. `await using w = await db.write("sync")` SHALL abort the transaction if the scope exits without `commit()`.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Node ID mapping

IDs SHALL be `bigint` holding the full unsigned 64-bit value, in arguments and in results.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Node literal mapping

The package SHALL map `string`, `boolean`, `bigint`, `number` and `Date` to their XSD datatypes; a `number` is `xsd:integer` when it is a safe integer and `xsd:double` otherwise. Other terms are tagged objects.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Single owner across workers and processes

A `Database` handle SHALL NOT be transferable to a `worker_thread`.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Node row streaming

Query results SHALL be an async iterable of rows. `rows.batches()` SHALL yield batches of up to 1024 rows, with each ID column as a `BigUint64Array`, and terms SHALL be decoded lazily per column.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Node errors

Errors SHALL be instances of `GraphlavaError` with a stable string `code`.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Node packaging

The package SHALL ship prebuilt N-API 9 binaries for linux-x64-gnu, linux-arm64-gnu, linux-x64-musl, darwin-arm64, darwin-x64 and win32-x64-msvc.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Node call overhead

The overhead the Node binding adds to an awaited `props()` point lookup SHALL be measured as p50 and p99 in microseconds above the same Rust call, together with event-loop delay.

Capability `node-binding`; full requirement and scenarios in `openspec/changes/v1-node-binding/specs/node-binding/spec.md`.

## Python API parity

The Python package SHALL expose `Database.open`, `read`, `write`, `submit`, `sparql`, `datalog` and `admin`, the core reads (`props`, `out`, `inc`, `stmt`, `hedge`, `lookup`), and every `CoreOp`.

Capability `python-binding`; full requirement and scenarios in `openspec/changes/v1-python-binding/specs/python-binding/spec.md`.

## Python term mapping

The package SHALL map `str`, `bool`, `int`, `float`, `decimal.Decimal` and timezone-aware `datetime` to their XSD datatypes, and other terms to `IRI`, `BNode` and `Literal`. IDs SHALL be `int` holding the full unsigned 64-bit value.

Capability `python-binding`; full requirement and scenarios in `openspec/changes/v1-python-binding/specs/python-binding/spec.md`.

## Python transactions as context managers

`with db.read() as r:` and `with db.write(Durability.SYNC) as w:` SHALL open a transaction. A `with` block that exits normally SHALL commit a write transaction, and an exception SHALL abort it and propagate.

Capability `python-binding`; full requirement and scenarios in `openspec/changes/v1-python-binding/specs/python-binding/spec.md`.

## GIL released during core work

Every call that reads or writes the store, parses or plans a query, or waits on a commit SHALL release the GIL for its duration. The package SHALL be importable and correct on free-threaded CPython 3.14t without re-enabling the GIL.

Capability `python-binding`; full requirement and scenarios in `openspec/changes/v1-python-binding/specs/python-binding/spec.md`.

## Single owner across fork

The package SHALL keep the single-owner rule under `os.fork` and `multiprocessing`. A `Database` handle used in a process other than the one that opened it SHALL raise `graphlava.ForkedHandleError` and SHALL NOT touch the file.

Capability `python-binding`; full requirement and scenarios in `openspec/changes/v1-python-binding/specs/python-binding/spec.md`.

## Python row batches

Query results SHALL be iterable row by row, and also SHALL be iterable in batches of up to 1024 rows. Terms SHALL be decoded lazily per column. `rows.ids()` SHALL return IDs without dictionary decoding.

Capability `python-binding`; full requirement and scenarios in `openspec/changes/v1-python-binding/specs/python-binding/spec.md`.

## Python errors

Every Rust `Error` variant SHALL map to a subclass of `graphlava.Error`, with the variant's fields as attributes.

Capability `python-binding`; full requirement and scenarios in `openspec/changes/v1-python-binding/specs/python-binding/spec.md`.

## Python packaging

The package SHALL ship abi3 wheels for CPython 3.10 and later, and free-threaded 3.14t wheels. Wheels SHALL cover Linux x86_64 and aarch64 (manylinux_2_28 and musllinux_1_2), macOS arm64 and x86_64, and Windows x86_64.

Capability `python-binding`; full requirement and scenarios in `openspec/changes/v1-python-binding/specs/python-binding/spec.md`.

## Python call overhead

The overhead the Python binding adds to a `props()` point lookup SHALL be measured as p50 and p99 in microseconds above the same Rust call.

Capability `python-binding`; full requirement and scenarios in `openspec/changes/v1-python-binding/specs/python-binding/spec.md`.
