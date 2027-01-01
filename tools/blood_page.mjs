// Given isolated page changes, the Blood step must reject stale examples and missing names.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import test from 'node:test';

const root = resolve(import.meta.dirname, '..');
function check(folder, output) {
  const args = ['-I', join(root, 'tools/blood_gate.py'), '--page', folder];
  if (output !== undefined) args.push('--example-output', output);
  const result = spawnSync('python3', args, { encoding: 'utf8', timeout: 1000 });
  assert.ifError(result.error);
  return result;
}
function copy() {
  mkdirSync(join(root, 'target'), { recursive: true });
  const folder = mkdtempSync(join(root, 'target/blood-page-'));
  for (const path of ['blood', 'src', 'Cargo.toml']) cpSync(join(root, path), join(folder, path), {
    recursive: true, filter: (path) => !path.split('/').includes('.blood'),
  });
  return folder;
}

test('User page states compiler risk, tested version, installation and source links', () => {
  const page = readFileSync(join(root, 'blood/README.md'), 'utf8');
  assert.match(page.slice(0, 300), /pre-alpha, changes often and is not for production use/);
  assert.match(page.slice(0, 300), /tested with Blood 0\.0\.25 only/);
  assert.match(page, /no package registry/);
  assert.match(page, /blood pkg add .*--rev FULL_COMMIT --path blood\/core/);
  assert.match(page, /\]\(core\/\)/);
  assert.match(page, /\]\(COMPILER-BUGS\.md\)/);
  assert.match(readFileSync(join(root, 'README.md'), 'utf8'), /\]\(blood\/README\.md\)/);
});

test('Page example code and live output match exactly', () => {
  assert.equal(check(root).status, 0);
  const folder = copy();
  const path = join(folder, 'blood/README.md');
  const original = readFileSync(path, 'utf8');
  writeFileSync(path, original.replace('namespace example', 'namespace stale'));
  assert.match(check(folder).stderr, /example code/);
  writeFileSync(path, original);
  const output = join(folder, 'output.txt');
  const expected = original.match(/```output\n([\s\S]*?)```/)[1];
  writeFileSync(output, expected);
  assert.equal(check(folder, output).status, 0);
  for (const bad of ['', `${expected}extra\n`, expected.trimEnd()]) {
    writeFileSync(output, bad);
    assert.match(check(folder, output).stderr, /example output/);
  }
});

test('Coverage distinguishes owners, traits, generic functions and explicit omissions', () => {
  const folder = copy();
  for (const source of [
    'pub fn added<T>() {}',
    'impl Fraction { pub fn value(&self) {} }',
    'pub trait Added { fn value(&self); }',
    'pub trait Added { operations!(extra(self) -> Self: "docs"); }',
    'pub trait Added { methods!(extra: "docs"); }',
  ]) {
    const path = join(folder, 'src/added.rs');
    writeFileSync(path, source);
    const result = check(folder);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /added|Fraction.value|Added.value|Added.extra/);
    writeFileSync(path, '// no public names\n');
  }
  const page = join(folder, 'blood/README.md');
  const original = readFileSync(page, 'utf8');
  writeFileSync(page, original.replace('`Dual.new`:', '`Dual.missing`:'));
  assert.match(check(folder).stderr, /Dual.new/);
  writeFileSync(page, original.replace('`Scalar.sin`:', '`Scalar.missing`:'));
  assert.match(check(folder).stderr, /Scalar.sin/);
});

test('Native restrictions also cover the example member', () => {
  const folder = copy();
  for (const [path, suffix] of [
    ['blood/example/example.blood', '\nextern fn foreign()\n'],
    ['blood/example/package.blood', '\nffi: []\n'],
  ]) {
    const file = join(folder, path);
    const original = readFileSync(file, 'utf8');
    writeFileSync(file, original + suffix);
    const result = spawnSync('python3', ['-I', join(root, 'tools/blood_gate.py'), '--sources', folder], {
      encoding: 'utf8', timeout: 1000,
    });
    assert.ifError(result.error);
    assert.notEqual(result.status, 0);
    assert.ok(result.stderr.includes(path), result.stderr);
    writeFileSync(file, original);
  }
});
