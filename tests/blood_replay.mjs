// Native replay acceptance tests. First build check.main into target/blood/replay.
// Run: nice -n 10 node --test tests/blood_replay.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { performance } from 'node:perf_hooks';

const root = resolve(import.meta.dirname, '..');
const target = join(root, 'target/blood');
mkdirSync(target, { recursive: true });
const disposable = mkdtempSync(join(target, 'cases-'));
let table;
let rows;

function run(program, args) {
  const started = performance.now();
  const result = spawnSync(program, args, {
    cwd: root, encoding: 'utf8', timeout: 59000, maxBuffer: 4 * 1024 * 1024,
    env: { ...process.env, CARGO_NET_OFFLINE: 'true', BLOOD_TOOLCHAIN_AUTO: '0', BLOOD_OFFLINE: '1' },
  });
  assert.ifError(result.error);
  assert.ok(performance.now() - started < 60000, 'each invocation finishes under one minute');
  return result;
}

function replay(name, lines, success = false) {
  const path = join(disposable, `${name}.tsv`);
  writeFileSync(path, `${lines.join('\n')}\n`);
  const result = run('/bin/bash', ['-c',
    'cd "$1" && ulimit -v 8388608 && exec nice -n 10 "$2" "$3"',
    'blood-replay', join(target, 'work'), join(target, 'replay'), path]);
  if (success) {
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout, `Compared ${lines.length} lines\n`);
    assert.equal(result.stderr, '');
  } else {
    assert.notEqual(result.status, 0);
    assert.match(result.stderr.trim().split('\n').at(-1), /^ERROR: the Blood functions and the table/);
  }
}

// Given the example, when run offline, then results come freshly from the Rust library.
test('Generate reference bits', () => {
  const result = run('nice', ['-n', '10', 'cargo', 'run', '--offline', '--locked',
    '--quiet', '-j', '2', '--example', 'blood_table']);
  assert.equal(result.status, 0, result.stderr);
  table = result.stdout;
  rows = table.trimEnd().split('\n');
  writeFileSync(join(target, 'table.tsv'), table);
  const source = readFileSync(join(root, 'examples/blood_table.rs'), 'utf8');
  assert.doesNotMatch(source, /include_(?:str|bytes)!|std::fs|File::/);
  for (const row of rows) {
    const [name, ...fields] = row.split('\t');
    if (name.startsWith('error.')) continue;
    const width = name.endsWith('_f32') ? 8 : 16;
    const bits = new RegExp(`^[0-9a-f]{${width}}(?:,[0-9a-f]{${width}})*$`);
    for (const field of fields.slice(0, -1)) assert.match(field, bits);
    assert.ok(bits.test(fields.at(-1)) || fields.at(-1) === 'BadStdDev');
  }
});

// Given the independent inventory, when counted, then every port and error variant is covered.
test('Complete reference coverage', () => {
  const counts = new Map();
  const keys = new Set();
  for (const row of rows) {
    const fields = row.split('\t');
    const key = fields.slice(0, -1).join('\t');
    assert.ok(!keys.has(key), `duplicate ${key}`);
    keys.add(key);
    counts.set(fields[0], (counts.get(fields[0]) ?? 0) + 1);
  }
  for (const suffix of ['', '_f32']) {
    for (const [name, count] of [['new', 294], ['exact', 21], ['value', 210], ['std_dev', 210]]) {
      assert.equal(counts.get(name + suffix), count);
    }
  }
  assert.equal(counts.get('error.BadStdDev'), 2);
  assert.equal(counts.get('error.BadCorrelation'), 1);
  assert.equal(counts.get('error.Unavailable'), 1);
  assert.equal(counts.size, 11);
  // None of bulk, fraction-to-float or Scalar fixture functions are ported by this workspace.
  const source = readFileSync(join(root, 'blood/core/measured.blood'), 'utf8');
  const ported = [...source.matchAll(/pub fn \w+\.(\w+)\(/g)].map(match => match[1]).sort();
  assert.deepEqual(ported, ['exact', 'exact_f32', 'new', 'new_f32', 'std_dev', 'std_dev_f32', 'value', 'value_f32']);
});

// Given a fresh table, when replayed (also reordered), then every bit and reason agrees exactly.
test('Replay exact results', () => {
  replay('fresh', rows, true);
  replay('reordered', [...rows].reverse(), true);
});

// Given disposable corrupted tables, when replayed, then row multiplicity and result changes fail.
test('Reject corrupted tables', () => {
  replay('missing', rows.slice(1));
  replay('duplicate', [...rows, rows[0]]);
  const changed = [...rows];
  changed[0] = `${changed[0].slice(0, -1)}1`;
  replay('changed-bit', changed);
  // Preserve the total count while replacing one case by a duplicate of another.
  replay('replacement-duplicate', [rows[1], ...rows.slice(1)]);
});

// Given unknown, omitted or wrong-reason cases, when replayed, then the final diagnostic is stable.
test('Reject incomplete or unknown cases', () => {
  replay('unknown', [...rows, 'unknown\t0000000000000000\t0000000000000000']);
  replay('missing-function', rows.filter(row => !row.startsWith('value_f32\t')));
  replay('wrong-reason', rows.map(row => row.startsWith('error.Unavailable\t') ? `${row}!` : row));
  replay('empty', []);
  replay('blank-row', [...rows, '']);
});

// Given repository sources, when inspected, then there are no services or unbounded test loops.
test('Replay guardrails', () => {
  for (const path of ['examples/blood_table.rs', 'blood/check/check.blood']) {
    const source = readFileSync(join(root, path), 'utf8');
    assert.doesNotMatch(source, /https?:\/\/|REST|Petri|logfile/);
  }
});

// Given stale outputs, when the Blood step runs twice, then both runs rebuild and execute all tests.
test('Fresh offline Blood gate', { timeout: 59000 }, () => {
  const started = performance.now();
  const expected = readdirSync(join(root, 'blood'), { recursive: true })
    .filter((path) => path.endsWith('_tests.blood') && !path.split('/').includes('.blood'))
    .reduce((count, path) => count + (readFileSync(join(root, 'blood', path), 'utf8')
      .match(/^\s*test\s+"/gm) ?? []).length, 0);
  assert.ok(expected > 0);
  for (let attempt = 0; attempt < 2; attempt += 1) {
    const store = join(target, 'work/.blood');
    mkdirSync(store, { recursive: true });
    writeFileSync(join(store, 'stale-result'), 'must be discarded');
    writeFileSync(join(target, 'table.tsv'), 'must be regenerated');
    const result = run('python3', ['-I', join(root, 'tools/blood_gate.py')]);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    const summaries = [...result.stdout.matchAll(/\bpicked=(\d+) executed=(\d+) passed=(\d+) failed=(\d+) skipped=(\d+) refused=(\d+)\b/g)];
    assert.equal(summaries.length, 1);
    assert.deepEqual(summaries[0].slice(1).map(Number), [expected, expected, expected, 0, 0, 0]);
    assert.ok(result.stdout.includes(`Compared ${rows.length} lines\n`));
    assert.equal(readFileSync(join(target, 'table.tsv'), 'utf8'), table);
    assert.ok(!existsSync(join(store, 'stale-result')));
    assert.ok(!existsSync(join(root, 'blood/.blood')));
    for (const member of ['core', 'check']) {
      assert.ok(!existsSync(join(root, 'blood', member, '.blood')));
    }
  }
  assert.ok(performance.now() - started < 60000);
});
