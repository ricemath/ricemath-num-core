// Isolated gate contracts: no Blood compiler is started by these cases.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import test from 'node:test';

const root = resolve(import.meta.dirname, '..');
const helper = join(root, 'tools/blood_gate.py');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
function run(args, input = '') {
  const result = spawnSync('python3', ['-I', helper, ...args], {
    input, encoding: 'utf8', timeout: 10000,
  });
  assert.ifError(result.error);
  return result;
}
function copy() {
  mkdirSync(join(root, 'target'), { recursive: true });
  const folder = mkdtempSync(join(root, 'target/blood-contract-'));
  cpSync(join(root, 'blood'), join(folder, 'blood'), {
    recursive: true, filter: (path) => !path.split('/').includes('.blood'),
  });
  cpSync(join(root, 'Cargo.toml'), join(folder, 'Cargo.toml'));
  return folder;
}

// Given live counters, when validated, then only complete fresh execution is accepted.
test('Require every native test to execute', () => {
  const valid = 'picked=10 executed=10 passed=10 failed=0 skipped=0 refused=0';
  assert.equal(run(['--summary', '10'], valid).status, 0);
  for (const [count, summary] of [
    [0, valid], [10, ''], [10, valid.replace('picked=10', 'picked=9')],
    [10, valid.replace('executed=10', 'executed=0 cached=10')],
    [10, valid.replace('passed=10', 'passed=9')],
    ...['failed', 'skipped', 'refused'].map((key) => [10, valid.replace(`${key}=0`, `${key}=1`)]),
    [10, `${valid}\n${valid}`], [10, valid.replace('refused=0', 'refused=0 cached=1')],
  ]) assert.notEqual(run(['--summary', String(count)], summary).status, 0, summary);
});

// Given isolated mutations, when checked, then the offending source is named.
test('Enforce native package restrictions', () => {
  assert.equal(run(['--sources', root]).status, 0);
  const mutations = [
    ['blood/core/package.blood', (s) => s.replace('0.1.3', '0.1.2')],
    ['blood/core/package.blood', (s) => s.replace('caps: []', 'caps: [.Fs]')],
    ['blood/core/package.blood', (s) => s.replace('caps: []', '')],
    ...['deps', 'test_deps', 'ffi'].map((key) =>
      ['blood/core/package.blood', (s) => s.replace('caps: []', `caps: [], ${key}: []`)]),
    ['blood/check/package.blood', (s) => s.replace('Package {', 'Package { ffi: [],')],
    ['blood/workspace.blood', (s) => s.replace(', toolchain: "0.0.25"', '')],
    ['blood/workspace.blood', (s) => s.replace('0.0.25', '0.0.24')],
    ['blood/core/measured.blood', (s) => `${s}\nextern fn foreign()`],
    ['blood/core/measured.blood', (s) => `${s}\nstd.sys.Fs.read_text("x")`],
    ...['exp', 'exp2', 'expm1', 'ln', 'log1p', 'log2', 'log10', 'pow', 'sin',
      'cos', 'sin_cos', 'tan', 'asin', 'acos', 'atan', 'atan2', 'sinh', 'cosh',
      'tanh', 'cbrt', 'hypot', 'erf', 'erfc'].map((name) =>
      ['blood/core/measured.blood', (s) => `${s}\nstd.f64.${name} (1.0)`]),
  ];
  const folder = copy();
  for (const [path, mutate] of mutations) {
    const original = readFileSync(join(folder, path), 'utf8');
    writeFileSync(join(folder, path), mutate(original));
    const result = run(['--sources', folder]);
    assert.notEqual(result.status, 0, path);
    assert.ok((result.stdout + result.stderr).includes(path), result.stderr);
    writeFileSync(join(folder, path), original);
  }
  const nativeTests = readdirSync(join(folder, 'blood'), { recursive: true })
    .filter((path) => path.endsWith('_tests.blood'))
    .map((path) => join(folder, 'blood', path));
  const tests = nativeTests.map((path) => readFileSync(path, 'utf8'));
  for (const path of nativeTests) writeFileSync(path, '// test "comment only"\n');
  const empty = run(['--sources', folder]);
  assert.notEqual(empty.status, 0);
  assert.match(empty.stderr, /no native source tests/);
  nativeTests.forEach((path, index) => writeFileSync(path, tests[index]));
  const source = join(folder, 'blood/core/measured.blood');
  writeFileSync(source, `${readFileSync(source, 'utf8')}\n// extern std.sys.Fs std.f64.exp(1.0)\n/* extern fn x() */\n`);
  assert.equal(run(['--sources', folder]).status, 0);
});

// Given a missing compiler, when the actual step is entered, then it fails before any pass.
test('Require the Blood compiler', () => {
  const start = gate.indexOf('step "native offline Blood');
  assert.ok(start > 0, 'the gate contains a Blood step');
  const end = gate.indexOf('\nprintf', start);
  const script = `${gate.slice(gate.indexOf('step()'), gate.indexOf('require_target()'))}
command() { return 1; }
${gate.slice(start, end)}`;
  const result = spawnSync('/bin/bash', ['-eu', '-c', script], {
    env: { PATH: '/nonexistent' }, encoding: 'utf8', timeout: 1000,
  });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /required tool blood/);
  assert.doesNotMatch(result.stdout + result.stderr, /skipped|passed|GATE GREEN/i);
  const availabilityOnly = script.replace(/require_tool\(\) \{[\s\S]*?\n\}/,
    'require_tool() { return 0; }');
  const fallback = spawnSync('/bin/bash', ['-eu', '-c', availabilityOnly], {
    env: { PATH: '/nonexistent' }, encoding: 'utf8', timeout: 1000,
  });
  assert.notEqual(fallback.status, 0);
  assert.match(fallback.stderr, /required tool blood/);
});

// Given gate ordering, when inspected, then one Blood step follows the final language build.
test('Full gate acceptance ordering', () => {
  assert.equal((gate.match(/step "native offline Blood/g) ?? []).length, 1);
  assert.ok(gate.indexOf('step "native offline Blood') > gate.indexOf('thumb-examples.rmeta'));
  assert.ok(gate.indexOf('step "native offline Blood') < gate.indexOf('step "fixtures match'));
  assert.ok(gate.indexOf('step "native offline Blood') < gate.lastIndexOf('GATE GREEN'));
});

// Given faulty replay programs, when challenged, then success or missing diagnostics fail the step.
test('Prove replay fault detection', () => {
  const folder = copy();
  const table = `sample\tinput\t${Buffer.from('sample').toString('hex')}\nsecond\tinput\t00\n`;
  writeFileSync(join(folder, 'table.tsv'), table);
  for (const mode of ['correct', 'accept-damage', 'wrong-diagnostic', 'wrong-count']) {
    writeFileSync(join(folder, 'replay'), `#!/usr/bin/env node
const fs = require('node:fs');
const path = process.argv[2];
if (path.endsWith('/table.tsv')) {
  console.log('Compared ${mode === 'wrong-count' ? 3 : 2} lines');
} else if ('${mode}' !== 'accept-damage') {
  console.error('${mode === 'wrong-diagnostic' ? 'other error' : 'ERROR: the Blood functions and the table differ'}');
  process.exitCode = 1;
}
`, { mode: 0o755 });
    const result = run(['--replay', folder]);
    assert.equal(result.status === 0, mode === 'correct', result.stdout + result.stderr);
    assert.equal(readFileSync(join(folder, 'table.tsv'), 'utf8'), table);
  }
});

// Given a command failure despite valid counters, when the step runs, then it cannot pass.
test('Reject a failing native test command', () => {
  const folder = copy();
  const bin = join(folder, 'bin');
  mkdirSync(bin);
  writeFileSync(join(bin, 'cargo'), '#!/bin/bash\nexit 0\n', { mode: 0o755 });
  writeFileSync(join(bin, 'blood'), `#!/bin/bash
case "$1" in
  --version) echo 'blood 0.0.25 (isolated test double)';;
  test) echo 'picked=10 executed=10 passed=10 failed=0 skipped=0 refused=0'; exit 9;;
esac
`, { mode: 0o755 });
  const result = spawnSync('python3', ['-I', helper], {
    cwd: folder, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    encoding: 'utf8', timeout: 10000,
  });
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /blood command failed \(9\): blood test/);
  assert.doesNotMatch(result.stdout, /Compared|GATE GREEN/);
});
