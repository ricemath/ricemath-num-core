import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const tools = ['node', 'cargo', 'ruff', 'rustup'];
const target = 'thumbv7em-none-eabihf';

function runGate({ missing, targets = target, rustupFails = false, workflow, component, msrvMissing = false } = {}) {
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
        if (rustupFails) body = 'exit 9';
        else if (msrvMissing) {
          body = `if [ "$1" = run ] && [ "$2" = 1.85 ]; then exit 1; fi\nprintf '%s\\n' '${targets}'`;
        } else body = `printf '%s\\n' '${targets}'`;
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
test('missing Rust 1.85 toolchain fails before cargo runs', () => {
  assertFailure(runGate({ msrvMissing: true }),
    'required Rust toolchain 1.85 is not installed (rustup toolchain install 1.85 --profile minimal)');
});
test('gate requires Rust 1.85 and has no SKIPPED path', () => {
  const script = readFileSync(gate, 'utf8');
  assert.equal(script.split('\n').filter((line) => line.includes('SKIPPED')).length, 0);
  const probes = script.split('\n').filter((line) => line.includes('rustup run 1.85 rustc --version'));
  assert.equal(probes.length, 2, script);
  assert.match(script, /step "MSRV 1\.85 check and compatibility tests"/);
  assert.match(script, /^resolve_msrv$/m);
  assert.match(script, /^resolve_msrv show$/m);
  assert.doesNotMatch(script, /\bhave(?:\(\)|\s+(?:rustup|ruff))/);
});

function runMsrvStep(rustupBody) {
  const script = readFileSync(gate, 'utf8');
  const fn = script.match(/^resolve_msrv\(\) \{\n[\s\S]*?\n\}/m);
  const match = script.match(/step "MSRV 1\.85 check and compatibility tests"\n([\s\S]*?)\nstep "/);
  assert.ok(fn, 'resolve_msrv must be present');
  assert.ok(match, 'MSRV step must be present');
  const root = mkdtempSync(join(tmpdir(), 'gate-msrv-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(bin, 'rustup'), `#!/bin/bash\n${rustupBody}\n`);
    chmodSync(join(bin, 'rustup'), 0o755);
    const cargoLog = join(root, 'cargo.log');
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\nprintf '%s\\n' "$*" >> ${JSON.stringify(cargoLog)}\nexit 0\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    const driver = join(root, 'run-msrv.sh');
    writeFileSync(driver, `#!/bin/bash
set -euo pipefail
fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
step() { printf '\\n== %s\\n' "$*"; }
J="-j 2"
CHECK=${JSON.stringify(join(root, 'check'))}
mkdir -p "$CHECK"
${fn[0]}
${match[1]}
`);
    chmodSync(driver, 0o755);
    const result = spawnSync('/bin/bash', [driver], {
      env: { HOME: root, PATH: `${bin}:/usr/bin:/bin` }, encoding: 'utf8', timeout: 5000,
    });
    const cargo = existsSync(cargoLog) ? readFileSync(cargoLog, 'utf8') : '';
    return { result, cargo };
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('MSRV step exits non-zero and prints no SKIPPED when rustup run 1.85 fails', () => {
  const { result, cargo } = runMsrvStep(`if [ "$1" = run ] && [ "$2" = 1.85 ]; then exit 1; fi
if [ "$1" = toolchain ]; then printf '%s\\n' 'stable-x86_64-unknown-linux-gnu'; exit 0; fi
exit 1`);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required Rust toolchain 1\.85 is not installed/);
  assert.equal(cargo, '');
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
});
test('MSRV step uses the installed 1.85.0 release when the 1.85 channel name is absent', () => {
  const { result, cargo } = runMsrvStep(`if [ "$1" = toolchain ]; then printf '%s\\n' '1.85.0-x86_64-unknown-linux-gnu'; exit 0; fi
if [ "$1" = run ] && [ "$2" = 1.85 ]; then exit 1; fi
if [ "$1" = run ]; then printf '%s\\n' 'rustc 1.85.0 (stub)'; exit 0; fi
exit 1`);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /rustc 1\.85\.0/);
  assert.match(cargo, /\+1\.85\.0-x86_64-unknown-linux-gnu check /);
  assert.match(cargo, /\+1\.85\.0-x86_64-unknown-linux-gnu test /);
  assert.match(cargo, /--test compatibility/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED/);
});

const repository = fileURLToPath(new URL('../../', import.meta.url));
const releaseStep = 'release files: CITATION.cff and .zenodo.json';

function checkRelease({ citation, zenodo } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    for (const [name, text] of [
      ['CITATION.cff', citation], ['.zenodo.json', zenodo],
    ]) {
      writeFileSync(join(root, name), text ?? readFileSync(join(repository, name), 'utf8'));
    }
    const script = readFileSync(gate, 'utf8');
    const block = script.match(/step "release files: CITATION.cff and .zenodo.json"\npython3 -I <<'PY'\n([\s\S]*?)\nPY/);
    assert.ok(block, `gate must include ${releaseStep}`);
    return spawnSync('python3', ['-I', '-c', block[1]], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('release files with empty owner fields pass the gate step', () => {
  const result = checkRelease();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const field of ['doi', 'orcid', 'date-released']) {
  test(`filled CITATION.cff ${field} fails the release gate step`, () => {
    const citation = readFileSync(join(repository, 'CITATION.cff'), 'utf8');
    const result = checkRelease({ citation: `${citation}\n${field}: "filled"\n` });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}
for (const field of ['doi', 'publication_date', 'orcid', 'title', 'license']) {
  test(`invalid .zenodo.json ${field} fails the release gate step`, () => {
    const zenodo = JSON.parse(readFileSync(join(repository, '.zenodo.json'), 'utf8'));
    if (field === 'orcid') zenodo.creators[0].orcid = 'filled';
    else zenodo[field] = 'filled';
    const result = checkRelease({ zenodo: JSON.stringify(zenodo) });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}

test('CI runs the setup, prerequisite tests and offline gate with pinned actions', () => {
  const workflow = readFileSync(join(repository, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
  assert.match(workflow, /toolchain: 1\.100\.1/);
  assert.match(workflow, /components: clippy, rustfmt/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
  const actions = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(actions.length, 2);
  for (const line of actions) assert.match(line, /uses: [\w/-]+@[a-f0-9]{40} # \S+/);
  const setup = readFileSync(join(repository, '.github/workflows/gate-setup.sh'), 'utf8');
  assert.match(setup, /rustup toolchain install 1\.85 --profile minimal/);
  assert.match(setup, /rustup target add thumbv7em-none-eabihf/);
  assert.match(setup, /python3 -m pip install --user --break-system-packages ruff==0\.17\.6/);
  assert.match(setup, /cargo fetch --locked/);
});

const packageStep = 'crates.io package: file list and size';
let cachedList;
function repositoryList() {
  if (cachedList === undefined) {
    const listed = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: repository, encoding: 'utf8', timeout: 30000,
    });
    assert.equal(listed.status, 0, listed.stderr);
    cachedList = listed.stdout;
  }
  return cachedList;
}

function checkPackage({ list, exit = 0 }) {
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(root, 'list.txt'), list);
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\ncat '${join(root, 'list.txt')}'\nexit ${exit}\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    const script = readFileSync(gate, 'utf8');
    const block = script.match(/step "crates\.io package: file list and size"\npython3 -I <<'PY'\n([\s\S]*?)\nPY/);
    assert.ok(block, `gate must include ${packageStep}`);
    return spawnSync('python3', ['-I', '-c', block[1]], {
      cwd: root, encoding: 'utf8', timeout: 5000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('the package list of this repository passes the crates.io package step', () => {
  const result = checkPackage({ list: repositoryList() });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test('an extra path fails the crates.io package step and is named', () => {
  const result = checkPackage({ list: `${repositoryList()}tools/gate.sh\n` });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /not allowed in the package: tools\/gate\.sh/);
  const tests = checkPackage({ list: `${repositoryList()}tests/compatibility.rs\n` });
  assert.equal(tests.status, 1, tests.stdout + tests.stderr);
  assert.match(tests.stderr, /not allowed in the package: tests\/compatibility\.rs/);
});
test('a list without LICENSE-MIT fails the crates.io package step', () => {
  const list = repositoryList().split('\n').filter((line) => line !== 'LICENSE-MIT').join('\n');
  const result = checkPackage({ list });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required path is not in the package: LICENSE-MIT/);
});
test('a failing cargo fails the crates.io package step', () => {
  const result = checkPackage({ list: 'Cargo.toml\n', exit: 1 });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches:/);
  assert.doesNotMatch(workflow, /secrets\./, 'no stored token');
  assert.doesNotMatch(workflow, /CARGO_REGISTRY_TOKEN: \$\{\{ secrets/);
  const [check, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish, 'job publish-crate');
  assert.match(check, /^  check:\n    runs-on: ubuntu-24\.04$/m);
  assert.doesNotMatch(check, /id-token/);
  assert.doesNotMatch(check, /tools\/gate\.sh/, 'the check job does not run the full gate');
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /cargo package --locked/);
  assert.match(check, /if: startsWith\(github\.ref, 'refs\/tags\/'\)[\s\S]*test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /needs: check/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /permissions:\n      contents: read\n      id-token: write\n/);
  assert.match(publish, /runs-on: ubuntu-24\.04/);
  assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}[\s\S]*found=true[\s\S]*found=false/);
  assert.match(publish, /id: auth\n        if: steps\.exists\.outputs\.found == 'false'\n        uses: rust-lang\/crates-io-auth-action@[a-f0-9]{40} # v1\.0\.6\n/);
  const publishSteps = publish.split(/^      - /m).slice(1)
    .filter((step) => /^run: cargo publish --locked$|^        run: cargo publish --locked$/m.test(step));
  assert.equal(publishSteps.length, 1, 'one cargo publish step');
  assert.match(publishSteps[0], /run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
  const actions = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(actions.length, 5);
  for (const line of actions) assert.match(line, /uses: [\w/-]+@[a-f0-9]{40} # \S+/);
}

test('the release workflow publishes with trusted publishing from a version tag only', () => {
  const workflow = readFileSync(join(repository, '.github/workflows/release.yml'), 'utf8');
  checkReleaseWorkflow(workflow);
});

test('the release workflow rejects a stored token, a missing id-token or a gate run in the check job', () => {
  const workflow = readFileSync(join(repository, '.github/workflows/release.yml'), 'utf8');
  checkReleaseWorkflow(workflow);
  const storedToken = workflow.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}',
    'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
  const noIdToken = workflow.replace('      id-token: write\n', '');
  const gateInCheck = workflow.replace('      - run: cargo fetch --locked\n',
    '      - run: nice -n 10 tools/gate.sh\n');
  for (const invalid of [storedToken, noIdToken, gateInCheck]) {
    assert.throws(() => checkReleaseWorkflow(invalid), { code: 'ERR_ASSERTION' });
  }
});
