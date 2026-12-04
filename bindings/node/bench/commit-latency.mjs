// Durability commit latency through Node vs Rust ([[17-benchmarks#Durability commit latency]]):
// 1-statement submits at sync / ordered / relaxed from 1, 8 and 64 concurrent
// callers; acknowledgment latency p50/p99 per level and commits per second.
// Two references per level, each on a fresh file:
//   rust_x1     the same submit timed inside Rust (`benchRustSubmit`), no JS at all;
//   blocking_x1 `submitSync` from JS, one caller (binding cost without the async hop).
// `deltaVsRust` is node_x1 minus rust_x1: what the Node binding adds to a commit.
//
//   node bench/commit-latency.mjs [--commits 400] [--out file.json]
import fs from 'node:fs';
import { createRequire } from 'node:module';
import { Database } from '../sync.mjs';
import { Database as AsyncDatabase } from '../index.mjs';
import { args, pct, environment, tempFile } from './common.mjs';

const require = createRequire(import.meta.url);
const { kNative } = require('../lib/database.js');
const opt = args({ commits: 400, out: '' });
const prefixes = { prefixes: { '': 'http://ex.org/' } };
const out = { benchmark: 'Durability commit latency', binding: 'node', environment: environment(), commits: opt.commits, unit: 'us', levels: {} };
const diff = (a, b) => ({ p50: a.p50 - b.p50, p99: a.p99 - b.p99 });

for (const level of ['sync', 'ordered', 'relaxed']) {
  const L = (out.levels[level] = {});
  for (const callers of [1, 8, 64]) {
    const db = await Database.open(tempFile('commit.glv'), prefixes);
    const lat = [];
    let next = 0;
    const t0 = process.hrtime.bigint();
    await Promise.all(
      Array.from({ length: callers }, async () => {
        while (next < opt.commits) {
          const i = next++;
          const s = process.hrtime.bigint();
          await db.submit([{ op: 'insert', s: `:c${i}`, p: ':p', o: i }], level);
          lat.push(Number(process.hrtime.bigint() - s) / 1000);
        }
      }),
    );
    const secs = Number(process.hrtime.bigint() - t0) / 1e9;
    L[`node_x${callers}`] = { ...pct(lat, [50, 99]), commitsPerSec: opt.commits / secs };
    await db.close();
  }
  // Blocking submits from JS, one caller.
  const db = Database.openSync(tempFile('commit-sync.glv'), prefixes);
  const lat = [];
  for (let i = 0; i < opt.commits; i++) {
    const s = process.hrtime.bigint();
    db.submitSync([{ op: 'insert', s: `:c${i}`, p: ':p', o: i }], level);
    lat.push(Number(process.hrtime.bigint() - s) / 1000);
  }
  L.blocking_x1 = pct(lat, [50, 99]);
  db.closeSync();
  // Rust: the same submit timed inside the addon.
  const rdb = await AsyncDatabase.open(tempFile('commit-rust.glv'), prefixes);
  L.rust_x1 = pct(Array.from(rdb[kNative].benchRustSubmit(level, opt.commits), (x) => x / 1000), [50, 99]);
  await rdb.close();
  L.deltaVsRust = diff(L.node_x1, L.rust_x1);
  L.asyncDeltaP50 = L.node_x1.p50 - L.blocking_x1.p50;
}
console.log(JSON.stringify(out, null, 2));
if (opt.out) fs.writeFileSync(opt.out, JSON.stringify(out, null, 2));
