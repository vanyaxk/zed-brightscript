// Loaded into the BrighterScript language server with `node --require`.
// Node also loads it into the server's worker threads.
const { isMainThread } = require('node:worker_threads');

if (!isMainThread) {
  // Worker threads log to stdout, which is the LSP channel: send that to stderr.
  process.stdout.write = process.stderr.write.bind(process.stderr);
} else {
  const write = process.stdout.write.bind(process.stdout);

  // The server uses Number.MAX_VALUE for "end of line" in some diagnostic ranges.
  // LSP positions are 32-bit, and an editor may drop the whole message. The
  // replacement is padded to the same length so Content-Length stays right.
  const HUGE = '1.7976931348623157e+308';
  const SAFE = '2147483647'.padEnd(HUGE.length, ' ');

  // The server handles file-change events but never asks the editor to watch
  // any files, so changes made outside the editor would go unnoticed.
  const WATCH_REQUEST = JSON.stringify({
    jsonrpc: '2.0',
    id: 'zed-brightscript-watch',
    method: 'client/registerCapability',
    params: {
      registrations: [
        {
          id: 'zed-brightscript-watch',
          method: 'workspace/didChangeWatchedFiles',
          registerOptions: {
            watchers: [{ globPattern: '**/*.{brs,bs,xml,json}' }, { globPattern: '**/manifest' }],
          },
        },
      ],
    },
  });
  let watching = false;

  process.stdout.write = (chunk, ...rest) => {
    let text = typeof chunk === 'string' ? chunk : Buffer.from(chunk).toString('utf8');
    const patched = text.includes(HUGE);
    if (patched) {
      text = text.split(HUGE).join(SAFE);
    }
    const result = write(patched ? text : chunk, ...rest);

    // The server's own first registration shows the client is ready for ours.
    if (!watching && text.includes('"client/registerCapability"')) {
      watching = true;
      write(`Content-Length: ${Buffer.byteLength(WATCH_REQUEST)}\r\n\r\n${WATCH_REQUEST}`);
    }
    return result;
  };
}
