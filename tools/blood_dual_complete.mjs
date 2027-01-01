// Given the dual API, require a precise omission for every unavailable declaration.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import test from 'node:test';

const root = resolve(import.meta.dirname, '..');
const names = ['new', 'constant', 'variable', 'parts', 'value', 'chain', 'chain2'];
function check(folder) {
  const result = spawnSync('python3', ['-I', join(root, 'tools/blood_gate.py'), '--dual-sources', folder], {
    encoding: 'utf8', timeout: 10000,
  });
  assert.ifError(result.error);
  return result;
}
function copy() {
  mkdirSync(join(root, 'target'), { recursive: true });
  const folder = mkdtempSync(join(root, 'target/dual-contract-'));
  for (const path of ['src/dual.rs', 'blood/core/dual.blood']) {
    mkdirSync(join(folder, path, '..'), { recursive: true });
    cpSync(join(root, path), join(folder, path));
  }
  return folder;
}

test('All seven dual declarations have explicit precision-specific reasons', () => {
  const result = check(root);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /7 dual functions, 14 precision-specific omissions/);
});

test('Reject missing, duplicated, empty and unknown dual omissions', () => {
  const folder = copy();
  const path = join(folder, 'blood/core/dual.blood');
  const original = readFileSync(path, 'utf8');
  for (const name of names.flatMap((name) => [name, `${name}_f32`])) {
    const line = original.split('\n').find((line) => line.startsWith(`// Not ported: ${name}:`));
    assert.ok(line, name);
    for (const source of [original.replace(`${line}\n`, ''), `${original}${line}\n`,
      original.replace(line, `// Not ported: ${name}: `), original.replace(line, line.replace(`${name}:`, 'unknown:'))]) {
      writeFileSync(path, source);
      const result = check(folder);
      assert.notEqual(result.status, 0, name);
      assert.match(result.stderr, /dual/);
    }
  }
});

test('Reject a changed Rust API or a counterfeit Blood implementation', () => {
  const folder = copy();
  const path = join(folder, 'blood/core/dual.blood');
  writeFileSync(path, `${readFileSync(path, 'utf8')}\npub fn value(x: f64) -> f64 { x }\n`);
  assert.notEqual(check(folder).status, 0);
  cpSync(join(root, 'blood/core/dual.blood'), path);
  const rust = join(folder, 'src/dual.rs');
  writeFileSync(rust, `${readFileSync(rust, 'utf8')}\npub fn extra() {}\n`);
  assert.notEqual(check(folder).status, 0);
});

// Given the live Rust table, every omitted dual key must remain an unknown function.
test('Replay rejects all unported dual names without inventing result rows', () => {
  const target = join(root, 'target/blood');
  const table = readFileSync(join(target, 'table.tsv'), 'utf8');
  assert.doesNotMatch(table, /^dual\./m);
  const folder = mkdtempSync(join(root, 'target/dual-replay-'));
  for (const name of names.flatMap((name) => [name, `${name}_f32`])) {
    const path = join(folder, `${name}.tsv`);
    writeFileSync(path, `${table}dual.${name}\t0000000000000000\t0000000000000000\n`);
    const result = spawnSync('/bin/bash', ['-c',
      'ulimit -v 8388608 && exec nice -n 10 "$1" "$2"',
      'dual-replay', join(target, 'replay'), path], {
      cwd: join(target, 'work'), encoding: 'utf8', timeout: 10000,
      env: { ...process.env, BLOOD_TOOLCHAIN_AUTO: '0', BLOOD_OFFLINE: '1' },
    });
    assert.ifError(result.error);
    assert.notEqual(result.status, 0, name);
    assert.match(result.stderr, /ERROR: the Blood functions and the table/);
  }
});
