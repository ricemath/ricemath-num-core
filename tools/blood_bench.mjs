// Benchmark contracts run without starting the compiler or measuring time.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import test from 'node:test';

const root = resolve(import.meta.dirname, '..');
const read = (path) => readFileSync(join(root, path), 'utf8');

// Given the public result functions, when inventoried, then 40 distinct benchmarks cover them or name omissions.
test('Benchmark coverage and inputs', { timeout: 59000 }, () => {
  const source = read('blood/bench/bench.blood');
  const page = read('blood/PERFORMANCE.md');
  const publicNames = readdirSync(join(root, 'blood/core'))
    .filter((p) => !p.endsWith('_tests.blood'))
    .flatMap((p) => [...read(`blood/core/${p}`).matchAll(/pub fn ([\w.]+)\([^\n]*?\) -> /g)].map((m) => m[1]));
  const names = [...source.matchAll(/pub fn bench_(\w+)\(mut b: std.perf.Bencher\) -> u64/g)].map((m) => m[1]);
  assert.equal(names.length, Math.min(40, publicNames.length));
  assert.equal(new Set(names).size, names.length);
  for (const name of publicNames) {
    if (names.includes(name.replaceAll('.', '_'))) assert.ok(source.includes(`.${name.split('.').at(-1)}(`));
    else assert.ok(page.includes(`\`${name}\``), name);
  }
  assert.equal((source.match(/while b.step\(\)/g) ?? []).length, 40);
  assert.equal((source.match(/acc = acc.wrapping_add\(/g) ?? []).length, 40);
  assert.equal((source.match(/^    acc$/gm) ?? []).length, 40);
  assert.match(source, /black_box\(\)/);
  assert.match(page, /examples\/blood_table.rs/);
  const table = read('examples/blood_table.rs');
  for (const input of ['1.5', '0.25', '0.5']) {
    assert.ok(table.includes(input), input);
    assert.ok(source.includes(input), input);
  }
  assert.match(table, /\(6, 3\)/);
  assert.match(source, /Fraction.new\(\(0u64, 6u64.black_box\(\)\), \(0u64, 3u64.black_box\(\)\)\)/);
  assert.match(table, /\(\(1_i128, 2_i128\), \(1_i128, 3_i128\)\)/);
  assert.match(table, /\(0.0f64, 4.0f64, 4\)/);
  assert.match(source, /Histogram.new\(0.0, 4.0, mut counts\)/);
  assert.doesNotMatch(source, /std\.(?:sys|os)\./);
  assert.doesNotMatch(page, /<!-- user-page -->/);
});

// Given isolated forbidden dependencies, when source validation runs, then each fails naming its file.
test('Compile benchmarks without timing and reject foreign dependencies', { timeout: 59000 }, () => {
  const gate = read('tools/blood_gate.py');
  assert.match(gate, /checked\(\["blood", "check"\], work \/ "bench"\)/);
  assert.doesNotMatch(gate, /\["blood", "(?:bench|profile)"/);
  assert.doesNotMatch(gate, /LD_LIBRARY_PATH|LIBRARY_PATH|\["(?:cc|gcc|clang)"/);
  mkdirSync(join(root, 'target'), { recursive: true });
  const folder = mkdtempSync(join(root, 'target/blood-bench-contract-'));
  cpSync(join(root, 'blood'), join(folder, 'blood'), {
    recursive: true, filter: (p) => !p.split('/').includes('.blood'),
  });
  cpSync(join(root, 'Cargo.toml'), join(folder, 'Cargo.toml'));
  const check = () => spawnSync('python3', ['-I', join(root, 'tools/blood_gate.py'), '--sources', folder], {
    encoding: 'utf8', timeout: 1000,
  });
  assert.equal(check().status, 0);
  for (const [path, suffix] of [
    ['blood/bench/bench.blood', '\nextern fn foreign()\n'],
    ['blood/bench/bench.blood', '\nextern service Foreign {}\n'],
    ['blood/bench/package.blood', '\nffi: []\n'],
    ['blood/bench/package.blood', '\ndeps: [Dep { name: "foreign_c" }]\n'],
    ['blood/bench/package.blood', '\ndeps: [Dep { name: "foreign_rust" }]\n'],
    ['blood/bench/package.blood', '\ncaps: [.Fs]\n'],
  ]) {
    const file = join(folder, path);
    const original = readFileSync(file, 'utf8');
    writeFileSync(file, original + suffix);
    const result = check();
    assert.ifError(result.error);
    assert.notEqual(result.status, 0, path);
    assert.ok(result.stderr.includes(path), result.stderr);
    writeFileSync(file, original);
  }
});
