// Run with: node --test tests/
//
// Each test starts a small stand-in for the language server with the preload
// loaded, as Zed does, and reads what reaches stdout (the LSP channel).
const assert = require('node:assert');
const { spawnSync } = require('node:child_process');
const path = require('node:path');
const { test } = require('node:test');

const PRELOAD = path.join(__dirname, '..', 'src', 'preload.cjs');
const HUGE = '1.7976931348623157e+308';

const frame = (message) => {
  const body = JSON.stringify(message);
  return `Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`;
};

/** Runs `script` as the server and returns its stdout and stderr. */
const runServer = (script) => {
  const result = spawnSync(process.execPath, ['--require', PRELOAD, '--eval', script], { encoding: 'utf8' });
  assert.strictEqual(result.status, 0, result.stderr);
  return result;
};

/** Splits an LSP stream into messages, checking each Content-Length. */
const parseFrames = (stream) => {
  const messages = [];
  let rest = Buffer.from(stream, 'utf8');
  while (rest.length > 0) {
    const headerEnd = rest.indexOf('\r\n\r\n');
    assert.notStrictEqual(headerEnd, -1, `no header in: ${rest}`);
    const length = Number(/Content-Length: (\d+)/.exec(rest.subarray(0, headerEnd).toString())[1]);
    const body = rest.subarray(headerEnd + 4, headerEnd + 4 + length);
    assert.strictEqual(body.length, length, 'Content-Length is longer than the body');
    messages.push(JSON.parse(body.toString('utf8')));
    rest = rest.subarray(headerEnd + 4 + length);
  }
  return messages;
};

test('other output passes through unchanged', () => {
  const message = frame({ jsonrpc: '2.0', id: 1, result: { text: 'żółw 🐢' } });
  const { stdout } = runServer(`process.stdout.write(${JSON.stringify(message)})`);
  assert.strictEqual(stdout, message);
});

test('buffers pass through as well as strings', () => {
  const message = frame({ jsonrpc: '2.0', id: 1, result: null });
  const { stdout } = runServer(`process.stdout.write(Buffer.from(${JSON.stringify(message)}))`);
  assert.strictEqual(stdout, message);
});

test('a column of Number.MAX_VALUE becomes a 32-bit one, and the length still fits', () => {
  const diagnostics = {
    jsonrpc: '2.0',
    method: 'textDocument/publishDiagnostics',
    params: { diagnostics: [{ range: { start: { line: 0, character: 0 }, end: { line: 0, character: Number.MAX_VALUE } } }] },
  };
  const sent = frame(diagnostics);
  assert.ok(sent.includes(HUGE));

  const { stdout } = runServer(`process.stdout.write(${JSON.stringify(sent)})`);
  assert.ok(!stdout.includes(HUGE));
  const [message] = parseFrames(stdout);
  assert.strictEqual(message.params.diagnostics[0].range.end.character, 2147483647);
});

test('file watching is asked for once, after the first registration of the server', () => {
  const registration = frame({ jsonrpc: '2.0', id: 0, method: 'client/registerCapability', params: { registrations: [] } });
  const { stdout } = runServer(`
    process.stdout.write(${JSON.stringify(frame({ jsonrpc: '2.0', id: 1, result: {} }))});
    process.stdout.write(${JSON.stringify(registration)});
    process.stdout.write(${JSON.stringify(registration)});
  `);
  const messages = parseFrames(stdout);
  assert.deepStrictEqual(
    messages.map((message) => message.id),
    [1, 0, 'zed-brightscript-watch', 0],
  );
  const [watch] = messages[2].params.registrations;
  assert.strictEqual(watch.method, 'workspace/didChangeWatchedFiles');
  assert.deepStrictEqual(
    watch.registerOptions.watchers.map((watcher) => watcher.globPattern),
    ['**/*.{brs,bs,xml,json}', '**/manifest'],
  );
});

test('a worker thread writes to stderr, not into the LSP channel', () => {
  const { stdout, stderr } = runServer(`
    const { Worker } = require('node:worker_threads');
    new Worker('process.stdout.write("log line from a worker")', { eval: true });
  `);
  assert.strictEqual(stdout, '');
  assert.ok(stderr.includes('log line from a worker'));
});
