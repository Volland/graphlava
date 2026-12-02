//! FFI host run of [[17-benchmarks#Binding overhead]]: the cost of the C ABI
//! that Swift and Kotlin pay, measured on the host. It times the workloads of
//! `crates/graphlava-py/bench/rust_baseline.rs` twice on the same file, once
//! through the Rust API and once through the `extern "C"` functions as a C
//! host calls them (status codes, out-parameters, caller-owned buffers,
//! 1024-row batches), and reports the difference per workload.
//!
//! The dataset is `py-agent-v1`: 4 statements per node (two `knows` edges,
//! `age`, `name`), seed 42. The edges and ages come from the 64-bit LCG of
//! `rust_baseline.rs`, not from Python's `random`, so the file has the shape
//! of the one `overhead.py` builds, not the same bytes. `--file` runs on an
//! existing file instead (for example one `overhead.py` built).
//!
//! The `SELECT` workloads: `select_10k_per_row` decodes every cell with one
//! `graphlava_term_decode` call (the row path); `select_10k_per_row_batched`
//! copies the IDs out of each 1024-row batch and decodes nothing, against the
//! same ID-only loop in Rust (the batch path, whose terms are decoded on
//! demand). Both are per row.
//!
//! ```sh
//! cargo run --release -p graphlava-ffi --example ffi_overhead -- \
//!     --statements 1000000 --runs 5 --out result.json \
//!     --baseline bench/results/binding-overhead-ffi.baseline.json
//! cargo run --release -p graphlava-ffi --example ffi_overhead -- \
//!     --statements 10000 --ops 300 --runs 1          # short local check
//! ```
//!
//! The result JSON goes to `--out`, or to stdout without it; the summary
//! table and the gate verdict go to stderr. With `--baseline` the run fails
//! (exit 1) when the lower end of the 95% bootstrap interval of the `props`
//! p50 overhead ratio to the baseline exceeds 1.2; a `null` baseline passes.

// @tg: verifies:: [[openspec:mobile-bindings#Complete C FFI]] {level: benchmark}

use std::ffi::{CStr, CString, c_char};
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::ptr;
use std::time::Instant;

use graphlava::{
    CoreOp, Database, Durability, Lang, OpenOptions, Reader, Term, TermRef, WriteRequest,
};
use graphlava_ffi::graphlava_status::GRAPHLAVA_OK;
use graphlava_ffi::*;

const EX: &str = "http://ex.org/";
const XSD_INTEGER: &str = "http://www.w3.org/2001/XMLSchema#integer";
const Q: &str = "PREFIX : <http://ex.org/> SELECT ?s ?age WHERE { ?s :age ?age } LIMIT 10000";
const WORKLOADS: [&str; 7] = [
    "props",
    "out_2hop",
    "select_10k_per_row",
    "select_10k_per_row_batched",
    "submit_1_ordered",
    "commit_sync",
    "commit_relaxed",
];
/// Quads per buffer on the first listing call; a larger result is retried
/// with the size the call reported, as the header's buffer convention says.
const QUADS: usize = 64;

/// The node sequence of `rust_baseline.rs`: a 64-bit LCG.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

fn iri(s: &str) -> Term {
    Term::iri(format!("{EX}{s}"))
}

fn cs(s: &str) -> CString {
    CString::new(s).expect("no NUL")
}

// ---- results -------------------------------------------------------------------

/// Latency samples of one workload in ns, as percentiles in µs and a
/// log-linear histogram (16 sub-buckets per power of two), as in
/// `rust_baseline.rs`.
struct Summary {
    n: usize,
    p50: f64,
    p99: f64,
    p999: f64,
    hist: Vec<(u64, u64)>,
}

impl Summary {
    fn of(mut ns: Vec<u64>) -> Summary {
        ns.sort_unstable();
        let q = |p: f64| ns[((ns.len() as f64 - 1.0) * p).round() as usize] as f64 / 1000.0;
        let mut hist = std::collections::BTreeMap::<u64, u64>::new();
        for v in &ns {
            let v = (*v).max(1);
            let e = 63 - v.leading_zeros() as u64;
            let sub = if e >= 4 { (v >> (e - 4)) & 15 } else { v & 15 };
            *hist.entry(e * 16 + sub).or_default() += 1;
        }
        Summary {
            n: ns.len(),
            p50: q(0.5),
            p99: q(0.99),
            p999: q(0.999),
            hist: hist.into_iter().collect(),
        }
    }

    fn json(&self) -> String {
        let h: Vec<String> = self
            .hist
            .iter()
            .map(|(k, c)| format!("[{k},{c}]"))
            .collect();
        format!(
            "{{\"n\":{},\"p50_us\":{:.3},\"p99_us\":{:.3},\"p999_us\":{:.3},\"hist_log16_ns\":[{}]}}",
            self.n,
            self.p50,
            self.p99,
            self.p999,
            h.join(",")
        )
    }
}

type Run = Vec<(&'static str, Summary)>;

fn get<'a>(run: &'a Run, name: &str) -> &'a Summary {
    &run.iter().find(|(k, _)| *k == name).expect("workload").1
}

fn run_json(run: &Run) -> String {
    let parts: Vec<String> = run
        .iter()
        .map(|(k, s)| format!("\"{k}\":{}", s.json()))
        .collect();
    format!("{{{}}}", parts.join(","))
}

fn overhead(ffi: &Run, rust: &Run) -> Vec<(&'static str, [f64; 3])> {
    WORKLOADS
        .iter()
        .map(|k| {
            let (f, r) = (get(ffi, k), get(rust, k));
            (*k, [f.p50 - r.p50, f.p99 - r.p99, f.p999 - r.p999])
        })
        .collect()
}

// ---- dataset ---------------------------------------------------------------------

/// `py-agent-v1` at `statements` statements; returns the node count.
fn build(path: &Path, statements: u64) -> u64 {
    let nodes = statements / 4;
    let mut rnd = Lcg(42);
    let db = Database::open(path, OpenOptions::default()).expect("open");
    for start in (0..nodes).step_by(2500) {
        let mut ops = Vec::new();
        for i in start..nodes.min(start + 2500) {
            let n = iri(&format!("n{i}"));
            for _ in 0..2 {
                ops.push(CoreOp::Insert {
                    s: n.clone().into(),
                    p: iri("knows").into(),
                    o: iri(&format!("n{}", rnd.next(nodes))).into(),
                    graph: None,
                });
            }
            ops.push(CoreOp::Set {
                s: n.clone().into(),
                p: iri("age").into(),
                o: TermRef::Term(Term::integer(rnd.next(90) as i64)),
            });
            ops.push(CoreOp::Set {
                s: n.into(),
                p: iri("name").into(),
                o: TermRef::Term(Term::string(format!("node {i}"))),
            });
        }
        db.submit(WriteRequest { ops }, Durability::Relaxed)
            .expect("build");
    }
    db.close().expect("close");
    nodes
}

// ---- Rust side (same calls as rust_baseline.rs) ------------------------------------

fn rust_run(path: &Path, nodes: u64, ops: usize) -> Run {
    let db = Database::open(path, OpenOptions::default()).expect("open");
    let r = db.read().unwrap();
    let knows = r.lookup(&iri("knows")).unwrap().expect("knows");
    let mut rng = Lcg(42);
    let ids: Vec<_> = (0..ops)
        .map(|_| {
            r.lookup(&iri(&format!("n{}", rng.next(nodes))))
                .unwrap()
                .expect("node")
        })
        .collect();
    let mut out = Run::new();

    let mut s = Vec::with_capacity(ops);
    for id in &ids {
        let t = Instant::now();
        black_box(r.props(*id).unwrap());
        s.push(t.elapsed().as_nanos() as u64);
    }
    out.push(("props", Summary::of(s)));

    let mut s = Vec::with_capacity(ops);
    for id in &ids {
        let t = Instant::now();
        for m in r.out(*id, Some(knows)).unwrap() {
            black_box(r.out(m.o, Some(knows)).unwrap());
        }
        s.push(t.elapsed().as_nanos() as u64);
    }
    out.push(("out_2hop", Summary::of(s)));
    drop(r);

    let (mut row_s, mut batch_s) = (Vec::new(), Vec::new());
    for _ in 0..5 {
        let t = Instant::now();
        let (txn, rows) = db.query_ids(Lang::Sparql, Q).unwrap();
        for row in &rows.rows {
            for id in row {
                black_box(txn.decode_row_id(&rows, *id).unwrap());
            }
        }
        row_s.push(t.elapsed().as_nanos() as u64 / rows.rows.len().max(1) as u64);
        drop(txn);
        let t = Instant::now();
        let (txn, rows) = db.query_ids(Lang::Sparql, Q).unwrap();
        for chunk in rows.rows.chunks(GRAPHLAVA_BATCH_ROWS) {
            for row in chunk {
                black_box(row.as_slice());
            }
        }
        batch_s.push(t.elapsed().as_nanos() as u64 / rows.rows.len().max(1) as u64);
        drop(txn);
    }
    out.push(("select_10k_per_row", Summary::of(row_s)));
    out.push(("select_10k_per_row_batched", Summary::of(batch_s)));

    for (name, d) in [
        ("submit_1_ordered", Durability::Ordered),
        ("commit_sync", Durability::Sync),
        ("commit_relaxed", Durability::Relaxed),
    ] {
        let n = commits(d == Durability::Sync, ops);
        let mut s = Vec::with_capacity(n);
        for i in 0..n {
            let req = WriteRequest {
                ops: vec![CoreOp::Set {
                    s: iri(&format!("n{}", i as u64 % nodes)).into(),
                    p: iri("tick").into(),
                    o: TermRef::Term(Term::integer(i as i64)),
                }],
            };
            let t = Instant::now();
            db.submit(req, d).unwrap();
            s.push(t.elapsed().as_nanos() as u64);
        }
        out.push((name, Summary::of(s)));
    }
    db.close().unwrap();
    out
}

fn commits(sync: bool, ops: usize) -> usize {
    if sync { ops.min(500) } else { ops.min(2000) }
}

// ---- FFI side (the C host) ---------------------------------------------------------

fn last_error() -> String {
    let mut p: *mut c_char = ptr::null_mut();
    // SAFETY: a valid out-pointer.
    unsafe { graphlava_last_error(&mut p) };
    if p.is_null() {
        return "no message".into();
    }
    // SAFETY: the library returned a NUL-terminated string, freed once below.
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    // SAFETY: returned by the library and not used again.
    unsafe { graphlava_string_free(p) };
    s
}

/// Every call is checked as a host checks it; a failure aborts the run.
fn ok(st: graphlava_status, what: &str) {
    if st != GRAPHLAVA_OK {
        panic!("{what}: {st:?}: {}", last_error());
    }
}

fn iri_arg(c: &CString) -> graphlava_arg {
    graphlava_arg {
        kind: GRAPHLAVA_TERM_IRI,
        id: 0,
        value: c.as_ptr(),
        datatype: ptr::null(),
        lang: ptr::null(),
    }
}

/// A listing call with the header's buffer convention: a stack-sized buffer
/// first, then one retry with the reported size.
fn listing(
    buf: &mut Vec<u64>,
    mut call: impl FnMut(*mut u64, usize, *mut usize) -> graphlava_status,
) {
    let mut n = 0usize;
    let cap = buf.capacity() / 4;
    buf.clear();
    ok(call(buf.as_mut_ptr(), cap, &mut n), "listing");
    if n > cap {
        buf.reserve(4 * n);
        let cap = buf.capacity() / 4;
        ok(call(buf.as_mut_ptr(), cap, &mut n), "listing");
    }
    // SAFETY: the call wrote `4 * n` integers into the buffer's capacity.
    unsafe { buf.set_len(4 * n) };
}

fn ffi_run(path: &Path, nodes: u64, ops: usize) -> Run {
    let cpath = cs(path.to_str().expect("UTF-8 path"));
    let mut db = ptr::null_mut();
    // SAFETY: valid strings and out-pointer; ABI version from the header.
    ok(
        unsafe { graphlava_open_ex(GRAPHLAVA_ABI_VERSION, cpath.as_ptr(), 0, &mut db) },
        "open",
    );
    let mut out = Run::new();

    let mut read = ptr::null_mut();
    // SAFETY: a live database handle and a valid out-pointer.
    ok(unsafe { graphlava_read_begin(db, &mut read) }, "read_begin");
    let lookup = |s: &str| {
        let c = cs(&format!("{EX}{s}"));
        let arg = iri_arg(&c);
        let mut id = 0u64;
        // SAFETY: a live read handle, an argument whose string outlives the call.
        ok(unsafe { graphlava_lookup(read, &arg, &mut id) }, "lookup");
        assert_ne!(id, 0, "{s} is not stored");
        id
    };
    let knows = lookup("knows");
    let mut rng = Lcg(42);
    let ids: Vec<u64> = (0..ops)
        .map(|_| lookup(&format!("n{}", rng.next(nodes))))
        .collect();
    let mut buf: Vec<u64> = Vec::with_capacity(4 * QUADS);
    let mut buf2: Vec<u64> = Vec::with_capacity(4 * QUADS);

    let mut s = Vec::with_capacity(ops);
    for &id in &ids {
        let t = Instant::now();
        // SAFETY: a live read handle; `listing` passes a buffer of `cap` quads.
        listing(&mut buf, |b, cap, n| unsafe {
            graphlava_props(read, id, b, cap, n)
        });
        black_box(&buf);
        s.push(t.elapsed().as_nanos() as u64);
    }
    out.push(("props", Summary::of(s)));

    let mut s = Vec::with_capacity(ops);
    for &id in &ids {
        let t = Instant::now();
        // SAFETY: as above.
        listing(&mut buf, |b, cap, n| unsafe {
            graphlava_out(read, id, knows, b, cap, n)
        });
        for q in buf.as_chunks::<4>().0 {
            // SAFETY: as above; quads are (s, p, o, id).
            listing(&mut buf2, |b, cap, n| unsafe {
                graphlava_out(read, q[2], knows, b, cap, n)
            });
            black_box(&buf2);
        }
        s.push(t.elapsed().as_nanos() as u64);
    }
    out.push(("out_2hop", Summary::of(s)));
    // SAFETY: the read handle is not used again.
    unsafe { graphlava_read_end(read) };

    let q = cs(Q);
    let query = || {
        let mut prep = ptr::null_mut();
        // SAFETY: a live database handle, a NUL-terminated text, a valid out-pointer.
        ok(
            unsafe { graphlava_prepare(db, GRAPHLAVA_LANG_SPARQL, q.as_ptr(), &mut prep) },
            "prepare",
        );
        let mut rows = ptr::null_mut();
        // SAFETY: live handles and a valid out-pointer.
        ok(unsafe { graphlava_query(db, prep, &mut rows) }, "query");
        // SAFETY: the prepared handle is not used again; rows does not borrow it.
        unsafe { graphlava_prepared_free(prep) };
        rows
    };
    let (mut row_s, mut batch_s) = (Vec::new(), Vec::new());
    for _ in 0..5 {
        // Row path: every cell decoded through the ABI.
        let t = Instant::now();
        let rows = query();
        let mut total = 0usize;
        loop {
            let (mut p, mut nr, mut nc) = (ptr::null(), 0usize, 0usize);
            // SAFETY: a live result handle and valid out-pointers.
            ok(
                unsafe { graphlava_rows_next_batch(rows, &mut p, &mut nr, &mut nc) },
                "next_batch",
            );
            if nr == 0 {
                break;
            }
            // SAFETY: the batch holds `nr * nc` IDs until the next call on `rows`.
            let batch = unsafe { std::slice::from_raw_parts(p, nr * nc) };
            for r in 0..nr {
                for c in 0..nc {
                    let mut term = graphlava_term {
                        kind: 0,
                        value: ptr::null_mut(),
                        datatype: ptr::null_mut(),
                        lang: ptr::null_mut(),
                    };
                    // SAFETY: a live result handle and a writable term.
                    ok(
                        unsafe { graphlava_term_decode(rows, batch[c * nr + r], &mut term) },
                        "term_decode",
                    );
                    if !term.value.is_null() {
                        // SAFETY: an owned NUL-terminated string of the term.
                        black_box(unsafe { CStr::from_ptr(term.value) }.to_bytes().len());
                    }
                    // SAFETY: decoded above, freed once.
                    unsafe { graphlava_term_free(&mut term) };
                }
            }
            total += nr;
        }
        // SAFETY: the result handle is not used again.
        unsafe { graphlava_rows_free(rows) };
        row_s.push(t.elapsed().as_nanos() as u64 / total.max(1) as u64);

        // Batch path: one crossing per 1024 rows, IDs copied out.
        let t = Instant::now();
        let rows = query();
        let mut total = 0usize;
        let mut copy: Vec<u64> = Vec::new();
        loop {
            let (mut p, mut nr, mut nc) = (ptr::null(), 0usize, 0usize);
            // SAFETY: as above.
            ok(
                unsafe { graphlava_rows_next_batch(rows, &mut p, &mut nr, &mut nc) },
                "next_batch",
            );
            if nr == 0 {
                break;
            }
            copy.clear();
            // SAFETY: as above.
            copy.extend_from_slice(unsafe { std::slice::from_raw_parts(p, nr * nc) });
            black_box(&copy);
            total += nr;
        }
        // SAFETY: as above.
        unsafe { graphlava_rows_free(rows) };
        batch_s.push(t.elapsed().as_nanos() as u64 / total.max(1) as u64);
    }
    out.push(("select_10k_per_row", Summary::of(row_s)));
    out.push(("select_10k_per_row_batched", Summary::of(batch_s)));

    let tick = cs(&format!("{EX}tick"));
    let xsd_integer = cs(XSD_INTEGER);
    for (name, d) in [
        ("submit_1_ordered", GRAPHLAVA_DURABILITY_ORDERED),
        ("commit_sync", GRAPHLAVA_DURABILITY_SYNC),
        ("commit_relaxed", GRAPHLAVA_DURABILITY_RELAXED),
    ] {
        let n = commits(d == GRAPHLAVA_DURABILITY_SYNC, ops);
        let mut s = Vec::with_capacity(n);
        for i in 0..n {
            let subj = cs(&format!("{EX}n{}", i as u64 % nodes));
            let lex = cs(&i.to_string());
            let args = [
                iri_arg(&subj),
                iri_arg(&tick),
                graphlava_arg {
                    kind: GRAPHLAVA_TERM_LITERAL,
                    id: 0,
                    value: lex.as_ptr(),
                    datatype: xsd_integer.as_ptr(),
                    lang: ptr::null(),
                },
            ];
            let t = Instant::now();
            let mut req = ptr::null_mut();
            // SAFETY: a valid out-pointer.
            ok(unsafe { graphlava_request_new(&mut req) }, "request_new");
            // SAFETY: a live request; three arguments whose strings outlive the call.
            ok(
                unsafe { graphlava_request_add(req, GRAPHLAVA_OP_SET, args.as_ptr(), 3) },
                "request_add",
            );
            let mut res = ptr::null_mut();
            // SAFETY: live handles and a valid out-pointer.
            ok(unsafe { graphlava_submit(db, req, d, &mut res) }, "submit");
            // SAFETY: both handles are not used again.
            unsafe {
                graphlava_result_free(res);
                graphlava_request_free(req);
            }
            s.push(t.elapsed().as_nanos() as u64);
        }
        out.push((name, Summary::of(s)));
    }
    // SAFETY: every handle of the database was freed above.
    ok(unsafe { graphlava_close(db) }, "close");
    out
}

// ---- gate ---------------------------------------------------------------------------

/// Lower end of the 95% bootstrap interval of the median ratio.
fn bootstrap_lower(ratios: &[f64], n: usize) -> f64 {
    let mut rnd = Lcg(7);
    let mut meds: Vec<f64> = (0..n)
        .map(|_| {
            let mut s: Vec<f64> = (0..ratios.len())
                .map(|_| ratios[rnd.next(ratios.len() as u64) as usize])
                .collect();
            median(&mut s)
        })
        .collect();
    meds.sort_by(f64::total_cmp);
    meds[(0.025 * n as f64) as usize]
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    if v.len() % 2 == 1 {
        v[m]
    } else {
        (v[m - 1] + v[m]) / 2.0
    }
}

/// `props_overhead_p50_us_median` of a baseline file: `None` when `null`.
fn baseline_value(text: &str) -> Option<f64> {
    let key = "\"props_overhead_p50_us_median\"";
    let rest = text[text.find(key).expect("baseline key") + key.len()..]
        .trim_start()
        .strip_prefix(':')
        .expect("baseline value")
        .trim_start();
    if rest.starts_with("null") {
        return None;
    }
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c)))
        .unwrap_or(rest.len());
    Some(rest[..end].parse().expect("baseline number"))
}

// ---- main ---------------------------------------------------------------------------

struct Args {
    statements: u64,
    ops: usize,
    runs: usize,
    file: Option<PathBuf>,
    out: Option<PathBuf>,
    baseline: Option<PathBuf>,
}

fn args() -> Args {
    let mut a = Args {
        statements: 1_000_000,
        ops: 100_000,
        runs: 5,
        file: None,
        out: None,
        baseline: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().unwrap_or_else(|| panic!("{k} needs a value"));
        match k.as_str() {
            "--statements" => a.statements = v().parse().expect("--statements"),
            "--ops" => a.ops = v().parse().expect("--ops"),
            "--runs" => a.runs = v().parse().expect("--runs"),
            "--file" => a.file = Some(v().into()),
            "--out" => a.out = Some(v().into()),
            "--baseline" => a.baseline = Some(v().into()),
            _ => panic!(
                "unknown argument {k}; use --statements N --ops N --runs N [--file F] [--out F] [--baseline F]"
            ),
        }
    }
    assert!(a.runs > 0 && a.ops > 0 && a.statements >= 4);
    a
}

fn main() -> ExitCode {
    let a = args();
    let dir = std::env::temp_dir().join(format!("graphlava-ffi-overhead-{}", std::process::id()));
    let (path, nodes) = match &a.file {
        Some(f) => (f.clone(), a.statements / 4),
        None => {
            std::fs::create_dir_all(&dir).expect("temp dir");
            let p = dir.join("overhead.glv");
            let nodes = build(&p, a.statements);
            (p, nodes)
        }
    };

    let mut runs = Vec::new();
    let mut p50s = Vec::new();
    for _ in 0..a.runs {
        let rust = rust_run(&path, nodes, a.ops);
        let ffi = ffi_run(&path, nodes, a.ops);
        let over = overhead(&ffi, &rust);
        p50s.push(over[0].1[0]);
        let o: Vec<String> = over
            .iter()
            .map(|(k, v)| {
                format!(
                    "\"{k}\":{{\"p50_us\":{:.3},\"p99_us\":{:.3},\"p999_us\":{:.3}}}",
                    v[0], v[1], v[2]
                )
            })
            .collect();
        runs.push(format!(
            "{{\"rust\":{},\"ffi\":{},\"overhead_us\":{{{}}}}}",
            run_json(&rust),
            run_json(&ffi),
            o.join(",")
        ));
        if runs.len() == a.runs {
            for (k, v) in &over {
                eprintln!("{k:28} overhead p50 {:9.3} µs  p99 {:9.3} µs", v[0], v[1]);
            }
        }
    }
    if a.file.is_none() {
        let _ = std::fs::remove_dir_all(&dir);
    }

    let commit = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    // SAFETY: a static NUL-terminated string.
    let version = unsafe { CStr::from_ptr(graphlava_version()) }.to_string_lossy();
    let unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let med = median(&mut p50s.clone());
    let result = format!(
        "{{\"benchmark\":\"Binding overhead\",\"binding\":\"ffi\",\"dataset\":\"py-agent-v1\",\
         \"seed\":42,\"statements\":{},\"ops\":{},\"runs\":[{}],\
         \"env\":{{\"os\":\"{}\",\"machine\":\"{}\",\"graphlava\":\"{version}\",\
         \"abi_version\":{GRAPHLAVA_ABI_VERSION},\"commit\":\"{commit}\",\"unix_time\":{unix}}},\
         \"props_overhead_p50_us_median\":{med:.3}}}",
        nodes * 4,
        a.ops,
        runs.join(","),
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    match &a.out {
        Some(p) => std::fs::write(p, result + "\n").expect("write --out"),
        None => println!("{result}"),
    }

    if let Some(b) = &a.baseline {
        let text = std::fs::read_to_string(b).expect("read --baseline");
        let Some(r) = baseline_value(&text) else {
            eprintln!("baseline not recorded yet: this run can become it");
            return ExitCode::SUCCESS;
        };
        let ratios: Vec<f64> = p50s.iter().map(|p| p / r).collect();
        let lower = bootstrap_lower(&ratios, 2000);
        eprintln!("props p50 overhead vs baseline: lower 95% bound {lower:.3}x");
        if lower > 1.2 {
            eprintln!("FAIL: p50 overhead regressed by more than 20%");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
