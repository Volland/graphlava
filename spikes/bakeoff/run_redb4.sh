#!/bin/sh
# v0-redb4 tasks 2.3 and 3.2: crash repair (C) at 10M and 100M and the 10M mix (A) on redb 4.6.0.
# Writes results/*-redb4*.json; the 2.6.4 results stay beside them for comparison.
cd "$(dirname "$0")" || exit 1
B=./target/release/bakeoff
mkdir -p logs data/crash
echo "C10 start $(date)"
$B crash-prep --n 10000000 --db data/crash/base-10M.redb --cache_mb 1024 > logs/C-prep-10M-redb4.log 2>&1
cp results/C-prep-10000000.json results/C-prep-10000000-redb4.json 2>/dev/null
$B crash-run --base data/crash/base-10M.redb --reps 3 --modes clean,uncommitted_big,after_noflush,after_flush,qr_after_noflush,qr_uncommitted_big --out results/C-crash-10M-redb4.json > logs/C-run-10M-redb4.log 2>&1
rm -f data/crash/base-10M.redb data/crash/base-10M.meta.json
echo "C100 start $(date)"
$B crash-prep --n 100000000 --db data/crash/base-100M.redb --cache_mb 8192 --batch 5000000 > logs/C-prep-100M-redb4.log 2>&1
BAKEOFF_BIG=100000 $B crash-run --base data/crash/base-100M.redb --reps 1 --modes clean,after_flush,qr_after_noflush,uncommitted_big,after_noflush --out results/C-crash-100M-redb4.json > logs/C-run-100M-redb4.log 2>&1
rm -f data/crash/base-100M.redb data/crash/base-100M.meta.json
echo "A start $(date)"
$B bake --engine redb4 --n 10000000 --phases lat,tp,probe --out results/A-bake-redb4-rerun-10000000.json > logs/A-redb4-rerun.log 2>&1
rm -rf data/bake-redb4-10000000
echo "ALLDONE $(date)"
