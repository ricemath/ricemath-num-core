import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const tools = ['node', 'cargo', 'ruff', 'rustup'];
const target = 'thumbv7em-none-eabihf';

function runGate({ missing, targets = target, rustupFails = false, workflow, component } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    copyFileSync(gate, join(root, 'tools/gate.sh'));
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of tools) {
      if (tool === missing) continue;
      let body = 'exit 0';
      if (tool === 'cargo') {
        body = 'echo "unexpected cargo invocation" >&2\nexit 73';
        if (workflow !== undefined || component) {
          body = `if [ "$2" = --version ]; then\n  [ "$1" != '${component ?? ''}' ] || exit 9\n  exit 0\nfi\n${body}`;
        }
      } else if (tool === 'rustup') {
        body = rustupFails ? 'exit 9' : `printf '%s\\n' '${targets}'`;
      } else if (tool === 'node') {
        body = `if [ "$1" = --test ]; then exit 0; fi\nexec '${process.execPath}' "$@"`;
      }
      const path = join(bin, tool);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    }
    if (workflow !== undefined) {
      if (workflow !== null) {
        mkdirSync(join(root, '.github/workflows'), { recursive: true });
        writeFileSync(join(root, '.github/workflows/ci.yml'), workflow);
      }
      writeFileSync(join(bin, 'python3'), '#!/bin/bash\nexit 0\n');
      chmodSync(join(bin, 'python3'), 0o755);
    }
    return spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
      env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function assertFailure(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing ${tool} fails before cargo runs`, () => {
    assertFailure(runGate({ missing: tool }), `required tool ${tool} is not installed`);
  });
}
test('missing required Rust target fails before cargo runs', () => {
  assertFailure(runGate({ targets: 'x86_64-unknown-linux-gnu' }),
    `required Rust target ${target} is not installed (rustup target add ${target})`);
});
test('rustup failure has an explicit diagnostic', () => {
  assertFailure(runGate({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const component of ['fmt', 'clippy']) {
  test(`missing cargo ${component} component fails explicitly`, () => {
    assertFailure(runGate({ component }), `required Rust component ${component === 'fmt' ? 'rustfmt' : 'clippy'} is not installed`);
  });
}
for (const ref of ['v4', `${'a'.repeat(39)} # v4`, 'a'.repeat(40)]) {
  test(`workflow action with invalid pin ${ref} fails`, () => {
    assertFailure(runGate({ workflow: `    - uses: actions/checkout@${ref}\n` }),
      'workflow actions must be pinned by full commit hash');
  });
}
for (const workflow of [null, `    - uses: actions/checkout@${'a'.repeat(40)} # v4\n`,
  `      uses: owner/repo/path@${'A'.repeat(40)} # v1.2.3\n`]) {
  test(`workflow check passes for ${workflow ?? 'absent folder'}`, () => {
    const result = runGate({ workflow });
    assert.ifError(result.error);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stdout, /== workflow actions are pinned by full commit hash/);
    assert.match(result.stderr, /unexpected cargo invocation/);
    assert.doesNotMatch(result.stderr, /workflow actions must be pinned/);
  });
}
test('gate preserves only the optional Rust 1.85 skip', () => {
  const script = readFileSync(gate, 'utf8');
  const skipped = script.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.deepEqual(skipped, ['  echo "SKIPPED: Rust 1.85 toolchain is not installed"']);
  assert.doesNotMatch(script, /\bhave(?:\(\)|\s+(?:rustup|ruff))/);
});
