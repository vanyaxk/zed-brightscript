# BrightScript for Zed

BrightScript (`.brs`) and BrighterScript (`.bs`, `.d.bs`) support for the
[Zed](https://zed.dev) editor, for Roku development.

## What you get

- Syntax highlighting, outline, bracket matching, auto-indent, text objects
- Diagnostics, hover, completion, go to definition, find references and
  document symbols from the
  [BrighterScript language server](https://github.com/rokucommunity/brighterscript)
- Snippets, and tasks to build and to sideload with `bsc`
- For SceneGraph component files, once you turn it on (see below): XML
  highlighting and outline, the code in `<script>` elements highlighted as
  BrightScript or BrighterScript, and the language server's diagnostics

Not included: debugging on a device, formatting.

## SceneGraph XML

`.xml` files are not only Roku components, so the extension does not take them
over. Map your component files to the `SceneGraph XML` language in the
project's `.zed/settings.json` (or in your user settings):

```json
{
  "file_types": {
    "SceneGraph XML": ["**/components/**/*.xml"]
  }
}
```

Start a pattern for a folder with `**/`. Other `.xml` files stay with the
language they had.

## Language server

The extension runs `bsc --lsp --stdio` with Node. It uses, in this order:

1. the command in `lsp.brighterscript.binary.path`, if you set one. Zed starts
   it as you wrote it, so give it its arguments too:
   `"arguments": ["--lsp", "--stdio"]`
2. `node_modules/brighterscript` at the root of the opened folder, when no
   version is pinned in the settings, so the editor reports what your build
   reports. It has to be 0.56.0 or newer, the first version that can run as a
   language server. With an older one, or when `node_modules/.bin/bsc` is
   left over from something else and the server does not start, set
   `useProjectServer` to `false`
3. a copy that Zed installs from npm and keeps up to date

Zed opens a project it has not seen before in Restricted Mode, where language
servers do not run. Trust the project to start the server.

## Settings

All settings go under `lsp.brighterscript` in Zed's settings, or in a project's
`.zed/settings.json`.

```json
{
  "lsp": {
    "brighterscript": {
      "binary": {
        "env": { "NODE_OPTIONS": "--max-old-space-size=4096" }
      },
      "settings": {
        "extension": {
          "useProjectServer": false
        },
        "brightscript": {
          "projects": [{ "path": "apps/tv/bsconfig.json" }],
          "languageServer": {
            "enableThreading": true,
            "logLevel": "log"
          }
        }
      }
    }
  }
}
```

| Setting | What it does |
| --- | --- |
| `binary.path`, `binary.arguments` | Run your own server command instead. There are no default arguments: pass `["--lsp", "--stdio"]`. Set `arguments` only together with `path`: on their own they replace the extension's arguments and the server does not start |
| `binary.env` | Extra environment variables for the server, on top of the project's shell environment |
| `settings.extension.useProjectServer` | `false` ignores the project's `node_modules/brighterscript`. Default `true`, or `false` when `version` is set |
| `settings.extension.version` | Install this version of `brighterscript`, as an exact version such as `"0.73.10"` (no range or tag), instead of the latest, and use it instead of the project's copy. All projects share one installed copy, so two projects with different pins reinstall it in turn |
| `settings.brightscript.projects` | Which `bsconfig.json` files or folders are projects. Without it the server looks for `bsconfig.json` files, then for folders with a `manifest` |
| `settings.brightscript.languageServer.*` | Passed to the server: `enableThreading`, `enableProjectDiscovery`, `projectDiscoveryMaxDepth`, `projectDiscoveryExclude`, `logLevel`, `maxWorkerThreads` |
| `settings.files.exclude`, `settings.search.exclude` | Glob maps of paths the server should skip |

## Tasks

All three tasks run the project's own `bsc`, so `brighterscript` has to be installed
in the project (`npm install --save-dev brighterscript`).

`bsc: build and sideload` takes the device address and developer password from
the project's `bsconfig.json`. `bsc: build and sideload to $ROKU_HOST` takes
them from the `ROKU_HOST` and `ROKU_PASSWORD` environment variables instead;
both have to be set, and they replace what `bsconfig.json` says.

## Known limits

- While a block is still being typed, an `if` without `then` does not indent
  the next line.
- An `if` or a loop with no closing keyword yet ends, for the highlighting and
  the outline, where the function around it ends. An `if` that already has an
  `else` or `else if`, and a `try`, do not: until they are closed, the rest of
  the file can lose its highlighting.
- A method signature inside an `interface` indents the next line one level too
  far.
- With a custom `binary.path`, the extension cannot keep the server's
  worker-thread logs out of the protocol stream, so threading is off unless you
  turn it on, and files changed outside the editor are not picked up.
- A large project (1,500 files) can take about 1.7 GB of memory in the server.
- In a SceneGraph XML file, a `<script>` that has attributes but no `type` is
  not highlighted as code.
- This extension and Zed's XML extension both bring a grammar called `xml`. If
  plain XML files lose their highlighting after you install, update or remove
  one of the two, restart Zed.

## Development

Install [Rust with rustup](https://rustup.rs), then in Zed run
`zed: install dev extension` and choose this folder. After a rebuild, restart
Zed to bring the language server back.

```sh
cargo test          # server-launch logic, the indent patterns, and that both languages' queries match
node --test tests/  # the script loaded into the language server (src/preload.cjs)
```

The query files and `tasks.json` in `languages/brightscript` and
`languages/brighterscript` are copies of each other: change both.

## Credits

The grammar and the highlight queries for BrightScript and BrighterScript are
adapted from the BrightScript language of ombu by Marco Martinelli (MIT). Its
repository, `github.com/smartinellimarco/ombu`, is no longer public.

SceneGraph XML files are parsed with
[tree-sitter-xml](https://github.com/tree-sitter-grammars/tree-sitter-xml)
(MIT), which Zed builds when it installs the extension. Their highlight and
indent queries are adapted from tree-sitter-xml and from the
[XML extension for Zed](https://github.com/sweetppro/zed-xml) (MIT).

The upstream notices are in `THIRD_PARTY_NOTICES.md`.

## License

MIT
