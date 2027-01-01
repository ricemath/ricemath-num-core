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
    cwd: root, encoding: 'utf8', timeout: 59000, maxBuffer: 16 * 1024 * 1024,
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
    if (/^bulk\.(?:limit_|histogram_)/.test(name)) {
      assert.ok(fields.length >= 2);
      assert.match(fields[0], /^[0-9a-f]{16}$/);
      if (name === 'bulk.limit_new') assert.match(fields.at(-1), /^[0-9a-f]{16},0,0$/);
      else if (name === 'bulk.limit_push') assert.match(fields.at(-1), /^[0-9a-f]{16},[0-9]+,[0-9]+$/);
      else if (name === 'bulk.limit_merge') assert.match(fields.at(-1), /^(?:Ok|LimitMismatch:limit_mismatch),[0-9a-f]{16},[0-9]+,[0-9]+$/);
      else if (['bulk.histogram_new', 'bulk.histogram_push'].includes(name)) assert.match(fields.at(-1), /^(?:Ok|BadHistogram:bad_histogram):[0-9,]*$/);
      else if (name === 'bulk.histogram_merge') assert.match(fields.at(-1), /^(?:Ok|EdgesMismatch:edges_mismatch):[0-9,]+$/);
      else if (name === 'bulk.histogram_quantile_bounds') assert.match(fields.at(-1), /^(?:None|[0-9a-f]{16},[0-9a-f]{16})$/);
      else assert.match(fields.at(-1), /^[0-9,]*$/);
      continue;
    }
    if (name === 'bulk.statistics_check') {
      assert.match(fields[0], /^[01]$/);
      assert.match(fields[1], /^[0-9,]*$/);
      assert.match(fields[2], /^[0-9]+$/);
      assert.match(fields[3], /^(?:Ok|GroupOutOfRange \{ row: [0-9]+ \}:group_out_of_range: row [0-9]+)$/);
      continue;
    }
    if (name.startsWith('bulk.')) {
      const decimal = /^(?:0|[1-9][0-9]*)$/;
      const bits = /^[0-9a-f]{16}(?:,[0-9a-f]{16})*$/;
      const state = /^(?:0|[1-9][0-9]*),(?:0|[1-9][0-9]*),(?:None|[0-9a-f]{16})$/;
      const method = name.slice(5);
      if (method === 'new') {
        assert.equal(fields.length, 2);
        assert.match(fields[0], decimal);
      } else {
        assert.ok(fields[0] === '' || bits.test(fields[0]));
        assert.match(fields[1], decimal);
        assert.equal(fields.length, ['push', 'push_f32'].includes(method) ? 5 : method === 'merge' ? 4 : 3);
        if (['push', 'push_f32', 'merge'].includes(method)) assert.match(fields[2], decimal);
        if (method === 'push') assert.match(fields[3], /^[0-9a-f]{16}$/);
        if (method === 'push_f32') assert.match(fields[3], /^[0-9a-f]{8}$/);
      }
      if (['count', 'failed'].includes(method)) assert.match(fields.at(-1), decimal);
      else if (['mean', 'variance', 'std_dev'].includes(method)) assert.match(fields.at(-1), /^(?:None|[0-9a-f]{16})$/);
      else if (['min', 'max'].includes(method)) assert.match(fields.at(-1), /^(?:None|[0-9]+,[0-9a-f]{16})$/);
      else assert.match(fields.at(-1), state);
      continue;
    }
    if (name.startsWith('fraction.')) {
      const decimal = /^-?(?:0|[1-9][0-9]*)(?:,-?(?:0|[1-9][0-9]*))*$/;
      const hex = name.endsWith('_f32') ? /^[0-9a-f]{8}$/ : /^[0-9a-f]{16}$/;
      if (name.startsWith('fraction.from_float_exact')) {
        assert.match(fields[0], hex);
        assert.ok(decimal.test(fields.at(-1)) || fields.at(-1) === 'None');
      } else if (name.startsWith('fraction.to_float')) {
        assert.match(fields[0], decimal);
        assert.ok(hex.test(fields.at(-1)) || fields.at(-1) === 'None');
      } else {
        for (const field of fields.slice(0, -1)) assert.match(field, decimal);
        assert.ok(decimal.test(fields.at(-1)) || fields.at(-1) === 'None');
      }
      continue;
    }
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
  for (const [name, count] of [
    ['new', 21], ['from_int', 8], ['numer', 15], ['denom', 15],
    ['is_zero', 15], ['is_positive', 15], ['is_integer', 15], ['checked_add', 14],
    ['checked_sub', 13], ['checked_mul', 13], ['checked_div', 13], ['checked_neg', 16],
    ['recip', 16], ['checked_powi', 16], ['to_float', 16], ['to_float_f32', 16],
    ['from_float_exact', 16], ['from_float_exact_f32', 12],
  ]) assert.equal(counts.get(`fraction.${name}`), count);
  const bulkNames = ['new', 'push', 'push_f32', 'push_failed', 'merge', 'reset', 'count', 'failed', 'mean', 'variance', 'std_dev', 'min', 'max'];
  for (const name of bulkNames) assert.ok(counts.get(`bulk.${name}`) >= 3, `bulk.${name}`);
  for (const name of ['limit_new', 'limit_push', 'limit_merge', 'histogram_new', 'histogram_push']) {
    assert.ok(counts.get(`bulk.${name}`) >= 3, name);
  }
  const finalNames = ['histogram_merge', 'histogram_quantile_bounds', 'histogram_counts',
    'histogram_bins', 'histogram_below', 'histogram_above', 'statistics_check'];
  for (const name of finalNames) assert.ok(counts.get(`bulk.${name}`) >= 3, name);
  assert.equal(counts.size, 54);
  const bulk = readFileSync(join(root, 'blood/core/bulk.blood'), 'utf8');
  assert.deepEqual([...bulk.matchAll(/pub fn RunningSummary\.(\w+)\(/g)].map(match => match[1]), bulkNames);
  const rustBulk = readFileSync(join(root, 'src/bulk.rs'), 'utf8');
  assert.equal([...rustBulk.matchAll(/pub (?:const )?fn /g)].length, 26);
  const declarations = [...bulk.matchAll(/pub fn (\w+)\.(\w+)\(/g)].map(m => `${m[1]}.${m[2]}`);
  assert.deepEqual(declarations, [
    ...bulkNames.map(name => `RunningSummary.${name}`),
    ...['new', 'push', 'merge'].map(name => `LimitCount.${name}`),
    ...['new', 'push', 'merge', 'quantile_bounds', 'counts', 'bins', 'below', 'above'].map(name => `Histogram.${name}`),
    'BulkStatistics.check',
  ]);
  assert.match(bulk, /^\/\/ Not ported: BulkStatistics\.record: .+$/m);
  // Every fixture's input sequence is independently present in the fresh table.
  const fixture = readFileSync(join(root, 'tests/fixtures/bulk_summary.tsv'), 'utf8');
  for (const line of fixture.split('\n').filter(line => /^[0-9]+\t/.test(line))) {
    const input = line.split('\t')[1];
    for (const name of bulkNames.filter(name => name !== 'new')) {
      assert.ok(rows.some(row => row.startsWith(`bulk.${name}\t${input}\t`)), `${name}: ${input}`);
    }
  }
  const fraction = readFileSync(join(root, 'blood/core/fraction.blood'), 'utf8');
  assert.deepEqual([...fraction.matchAll(/pub fn Fraction\.(\w+)\(/g)].map(match => match[1]),
    ['new', 'from_int', 'numer', 'denom', 'is_zero', 'is_positive', 'is_integer', 'checked_add',
    'checked_sub', 'checked_mul', 'checked_div', 'checked_neg', 'recip', 'checked_powi',
    'to_float', 'to_float_f32', 'from_float_exact', 'from_float_exact_f32']);
  // Scalar fixture functions remain outside this slice.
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
  for (const name of ['new', 'from_int', 'numer', 'denom', 'is_zero', 'is_positive', 'is_integer', 'checked_add',
    'checked_sub', 'checked_mul', 'checked_div', 'checked_neg', 'recip', 'checked_powi',
    'to_float', 'to_float_f32', 'from_float_exact', 'from_float_exact_f32']) {
    replay(`missing-fraction-${name}`, rows.filter(row => !row.startsWith(`fraction.${name}\t`)));
  }
  for (const name of ['new', 'push', 'push_f32', 'push_failed', 'merge', 'reset', 'count', 'failed', 'mean', 'variance', 'std_dev', 'min', 'max']) {
    replay(`missing-bulk-${name}`, rows.filter(row => !row.startsWith(`bulk.${name}\t`)));
  }
  for (const name of ['limit_new', 'limit_push', 'limit_merge', 'histogram_new', 'histogram_push']) {
    replay(`missing-bulk-${name}`, rows.filter(row => !row.startsWith(`bulk.${name}\t`)));
    replay(`wrong-bulk-${name}`, rows.map(row => row.startsWith(`bulk.${name}\t`) ? `${row}!` : row));
  }
  for (const name of ['histogram_merge', 'histogram_quantile_bounds', 'histogram_counts',
    'histogram_bins', 'histogram_below', 'histogram_above', 'statistics_check']) {
    replay(`missing-final-${name}`, rows.filter(row => !row.startsWith(`bulk.${name}\t`)));
    replay(`wrong-final-${name}`, rows.map(row => row.startsWith(`bulk.${name}\t`) ? `${row}!` : row));
  }
  replay('unknown-bulk-function' , [...rows, 'bulk.unknown\t0\t0']);
  replay('wrong-bulk-result', rows.map(row => row.startsWith('bulk.mean\t') ? `${row}!` : row));
  replay('wrong-fraction-result', rows.map(row => row.startsWith('fraction.new\t6\t-4\t')
    ? 'fraction.new\t6\t-4\t3,2' : row));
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
