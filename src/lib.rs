use std::{collections::HashMap, env, fs};

use zed_extension_api::{
    self as zed,
    serde_json::{json, Value},
    settings::{CommandSettings, LspSettings},
    Result,
};

/// Must match the `[language_servers.<id>]` key in extension.toml. It is also
/// the key users put under `lsp` in their Zed settings.
const SERVER_ID: &str = "brighterscript";
const PACKAGE_NAME: &str = "brighterscript";
const CLI_PATH: &str = "node_modules/brighterscript/dist/cli.js";
const PACKAGE_JSON_PATH: &str = "node_modules/brighterscript/package.json";
/// What a package manager puts next to an installed `brighterscript`.
const PROJECT_BIN_PATH: &str = "node_modules/.bin/bsc";

/// Loaded into the server with `node --require`; see the file for what it does.
const PRELOAD: &str = include_str!("preload.cjs");
const PRELOAD_FILE: &str = "brighterscript-preload.cjs";

/// Key inside `lsp.brighterscript.settings` for options read by this extension
/// rather than by the server.
const EXTENSION_SETTINGS_KEY: &str = "extension";

#[derive(PartialEq, Debug)]
struct ExtensionSettings {
    /// Use the project's own `node_modules/brighterscript` when it has one.
    /// On unless turned off, or unless a version is pinned and this is not set.
    use_project_server: bool,
    /// Version of `brighterscript` to install instead of the latest one.
    version: Option<String>,
}

/// True for `1.2.3` and `1.2.3-alpha.4`. npm also takes ranges, tags, URLs and
/// other package names where a version goes, and a project's settings must not
/// be able to put those into the copy that every project shares. Nor `1.02.3`:
/// npm installs `1.2.3` for it, which never equals the pin, so every start
/// would install again.
fn is_exact_version(version: &str) -> bool {
    let (release, prerelease) = match version.split_once('-') {
        Some((release, prerelease)) => (release, Some(prerelease)),
        None => (version, None),
    };
    let is_number = |part: &str| {
        !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'))
    };
    release.split('.').count() == 3
        && release.split('.').all(is_number)
        && prerelease.is_none_or(|prerelease| {
            !prerelease.is_empty()
                && prerelease
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
        })
}

impl ExtensionSettings {
    fn from_lsp_settings(settings: Option<&Value>) -> Self {
        let extension = settings.and_then(|settings| settings.get(EXTENSION_SETTINGS_KEY));
        let option = |name: &str| extension.and_then(|extension| extension.get(name));
        // A version that is not text, such as the number 0.73, is kept as
        // written so that it is reported rather than ignored.
        let version = option("version")
            .filter(|version| !version.is_null())
            .map(|version| {
                version
                    .as_str()
                    .map_or_else(|| version.to_string(), str::to_string)
            });
        Self {
            // Someone who pins a version wants that version, not the project's.
            use_project_server: option("useProjectServer")
                .and_then(Value::as_bool)
                .unwrap_or(version.is_none()),
            version,
        }
    }
}

struct BrightScriptExtension {
    /// The installed copy is the latest version: checked in this session, and
    /// no pinned version has been installed over it since.
    installed_is_latest: bool,
}

impl BrightScriptExtension {
    fn installed_cli_exists(&self) -> bool {
        fs::metadata(CLI_PATH).is_ok_and(|stat| stat.is_file())
    }

    /// Path to the copy of `bsc` that Zed installs into the extension's work
    /// directory, installing or updating it first when needed.
    fn installed_cli_path(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        pinned_version: Option<&str>,
    ) -> Result<String> {
        let cli_exists = self.installed_cli_exists();
        // The update check runs once per session.
        let checked = pinned_version.is_none() && self.installed_is_latest;
        if !(checked && cli_exists) {
            // All projects share one installed copy. After a pinned install,
            // a project without a pin has to check again. So it does after a
            // check or an update that failed, as when offline.
            self.installed_is_latest = match pinned_version {
                Some(version) => {
                    self.install(language_server_id, version, true)?;
                    false
                }
                None => match latest_version(language_server_id, cli_exists)? {
                    Some(version) => self.install(language_server_id, &version, false)?,
                    None => false,
                },
            };
        }
        absolute_work_dir_path(CLI_PATH)
    }

    /// Installs `version` unless that version is already there. Returns
    /// whether `version` is the installed one afterwards.
    fn install(
        &self,
        language_server_id: &zed::LanguageServerId,
        version: &str,
        pinned: bool,
    ) -> Result<bool> {
        // An installed copy whose version cannot be read is installed again.
        let installed = zed::npm_package_installed_version(PACKAGE_NAME)
            .ok()
            .flatten();
        if self.installed_cli_exists() && installed.as_deref() == Some(version) {
            return Ok(true);
        }
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::Downloading,
        );
        let result = zed::npm_install_package(PACKAGE_NAME, version);
        if !self.installed_cli_exists() {
            result?;
            return Err(format!(
                "installed package '{PACKAGE_NAME}' did not contain expected path '{CLI_PATH}'"
            ));
        }
        // A pinned version that fails to install is an error. A failed update
        // to the latest version is not, while an older copy works.
        if pinned {
            result?;
            return Ok(true);
        }
        Ok(result.is_ok())
    }
}

/// The latest published version, or `None` when it cannot be looked up (as
/// when offline) and a copy is already installed: that copy is used then.
fn latest_version(
    language_server_id: &zed::LanguageServerId,
    cli_exists: bool,
) -> Result<Option<String>> {
    zed::set_language_server_installation_status(
        language_server_id,
        &zed::LanguageServerInstallationStatus::CheckingForUpdate,
    );
    match zed::npm_package_latest_version(PACKAGE_NAME) {
        Ok(version) => Ok(Some(version)),
        Err(_) if cli_exists => Ok(None),
        Err(error) => Err(error),
    }
}

/// Absolute path of a file in the extension's work directory.
fn absolute_work_dir_path(relative_path: &str) -> Result<String> {
    Ok(env::current_dir()
        .map_err(|error| error.to_string())?
        .join(relative_path)
        .to_string_lossy()
        .to_string())
}

/// Writes the preload script to the work directory and returns its path.
fn write_preload() -> Result<String> {
    if fs::read_to_string(PRELOAD_FILE).ok().as_deref() != Some(PRELOAD) {
        fs::write(PRELOAD_FILE, PRELOAD)
            .map_err(|error| format!("failed to write {PRELOAD_FILE}: {error}"))?;
    }
    absolute_work_dir_path(PRELOAD_FILE)
}

fn lsp_settings(worktree: &zed::Worktree) -> Option<LspSettings> {
    LspSettings::for_worktree(SERVER_ID, worktree).ok()
}

/// True when the user points `lsp.brighterscript.binary.path` at their own server.
fn uses_custom_binary(binary: Option<&CommandSettings>) -> bool {
    binary.is_some_and(|binary| binary.path.is_some())
}

/// The project's shell environment, with `lsp.brighterscript.binary.env` on top.
fn command_env(
    worktree: &zed::Worktree,
    binary: Option<&CommandSettings>,
) -> Vec<(String, String)> {
    let mut env: HashMap<String, String> = worktree.shell_env().into_iter().collect();
    if let Some(user_env) = binary.and_then(|binary| binary.env.clone()) {
        env.extend(user_env);
    }
    env.into_iter().collect()
}

/// `bsc --lsp` first shipped in brighterscript 0.56.0.
fn supports_lsp_flag(version: &str) -> bool {
    let mut parts = version.split('.').map(|part| part.parse::<u32>().ok());
    match (parts.next().flatten(), parts.next().flatten()) {
        (Some(major), Some(minor)) => (major, minor) >= (0, 56),
        _ => false,
    }
}

/// The version in a `package.json`.
fn package_version(package_json: &str) -> Option<String> {
    let package: Value = zed::serde_json::from_str(package_json).ok()?;
    Some(package.get("version")?.as_str()?.to_string())
}

/// False only for a version that is known to be too old. Zed reads no files
/// in folders that git ignores, as `node_modules` mostly is, so the version of
/// the project's copy is often unknown.
fn can_run_as_server(version: Option<&str>) -> bool {
    version.is_none_or(supports_lsp_flag)
}

/// The project's own `brighterscript`, when it has one that can run as a
/// language server. Using it keeps the diagnostics in the editor the same as
/// the ones from the project's build.
fn project_cli_path(worktree: &zed::Worktree) -> Option<String> {
    // `which` looks on the disk, where `read_text_file` only knows the files
    // Zed has indexed.
    let bin = worktree.which(PROJECT_BIN_PATH)?;
    let version = worktree
        .read_text_file(PACKAGE_JSON_PATH)
        .ok()
        .and_then(|package_json| package_version(&package_json));
    if !can_run_as_server(version.as_deref()) {
        return None;
    }
    cli_of_project_bin(&bin)
}

/// The CLI of the project whose `node_modules/.bin/bsc` is at `bin`.
fn cli_of_project_bin(bin: &str) -> Option<String> {
    // Not joined to `worktree.root_path()`: with one file open in Zed, that is
    // the file, while `which` looked in its folder. Cut as text, because a
    // Windows path has `\`, which `Path` does not split on in WASM.
    let project = &bin[..bin.rfind("node_modules")?];
    Some(format!("{project}{CLI_PATH}"))
}

fn lsp_args() -> Vec<String> {
    vec!["--lsp".to_string(), "--stdio".to_string()]
}

fn merge(base: &mut Value, overlay: Value) {
    match (base, overlay) {
        (Value::Object(base), Value::Object(overlay)) => {
            for (key, value) in overlay {
                merge(base.entry(key).or_insert(Value::Null), value);
            }
        }
        (base, overlay) => *base = overlay,
    }
}

/// What the server gets for `workspace/configuration`: the user's settings on
/// top of this extension's defaults, without the extension's own options.
fn workspace_configuration(user_settings: Option<Value>, custom_binary: bool) -> Value {
    // The server asks for the `brightscript`, `files` and `search` sections.
    // A user-supplied binary runs without the preload that keeps worker-thread
    // logs off stdout, so threading is off there unless the user turns it on.
    let mut configuration = json!({
        "brightscript": {
            "languageServer": {
                "enableThreading": !custom_binary
            }
        }
    });
    if let Some(user_settings) = user_settings {
        merge(&mut configuration, user_settings);
    }
    if let Value::Object(configuration) = &mut configuration {
        configuration.remove(EXTENSION_SETTINGS_KEY);
    }
    configuration
}

impl zed::Extension for BrightScriptExtension {
    fn new() -> Self {
        Self {
            installed_is_latest: false,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let settings = lsp_settings(worktree);
        let binary = settings
            .as_ref()
            .and_then(|settings| settings.binary.as_ref());
        let env = command_env(worktree, binary);

        // With `lsp.brighterscript.binary.path` set, Zed starts that command
        // itself and does not call this.

        let extension_settings = ExtensionSettings::from_lsp_settings(
            settings
                .as_ref()
                .and_then(|settings| settings.settings.as_ref()),
        );
        if let Some(version) = extension_settings.version.as_deref() {
            if !is_exact_version(version) {
                return Err(format!(
                    "lsp.{SERVER_ID}.settings.{EXTENSION_SETTINGS_KEY}.version must be an exact version such as \"0.73.10\", not {version:?}"
                ));
            }
        }
        let project_cli = extension_settings
            .use_project_server
            .then(|| project_cli_path(worktree))
            .flatten();
        let cli_path = match project_cli {
            Some(path) => path,
            None => {
                self.installed_cli_path(language_server_id, extension_settings.version.as_deref())?
            }
        };

        let mut args = vec!["--require".to_string(), write_preload()?, cli_path];
        args.extend(lsp_args());
        Ok(zed::Command {
            command: zed::node_binary_path()?,
            args,
            env,
        })
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<Value>> {
        let settings = lsp_settings(worktree);
        let custom_binary = uses_custom_binary(
            settings
                .as_ref()
                .and_then(|settings| settings.binary.as_ref()),
        );
        let user_settings = settings.and_then(|settings| settings.settings);
        Ok(Some(workspace_configuration(user_settings, custom_binary)))
    }
}

zed::register_extension!(BrightScriptExtension);

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn lsp_flag_needs_0_56() {
        assert!(supports_lsp_flag("0.56.0"));
        assert!(supports_lsp_flag("0.73.10"));
        assert!(supports_lsp_flag("1.0.0-alpha.48"));
        assert!(!supports_lsp_flag("0.55.2"));
        assert!(!supports_lsp_flag("garbage"));
    }

    #[test]
    fn only_an_exact_version_can_be_pinned() {
        for version in ["0.73.10", "1.0.0", "1.0.0-alpha.48", "1.0.0-rc-1"] {
            assert!(is_exact_version(version), "{version}");
        }
        for version in [
            "",
            "latest",
            "next",
            "^0.70.0",
            "0.70",
            "0.70.x",
            "v0.70.0",
            "0.70.0 ",
            "0.070.0",
            "00.70.0",
            "1.0.0-",
            "1.0.0-a/b",
            "npm:other@1.0.0",
            "file:../x",
            "github:user/repo",
            "https://example.com/x.tgz",
        ] {
            assert!(!is_exact_version(version), "{version:?}");
        }
    }

    #[test]
    fn the_project_server_is_refused_only_when_known_to_be_too_old() {
        let version = |package_json| package_version(package_json);
        assert_eq!(
            version(r#"{"version": "0.73.10"}"#).as_deref(),
            Some("0.73.10")
        );
        assert_eq!(version("not json"), None);
        assert_eq!(version("{}"), None);

        assert!(can_run_as_server(Some("0.56.0")));
        assert!(!can_run_as_server(Some("0.55.2")));
        // `node_modules` is ignored by git: Zed cannot read the version.
        assert!(can_run_as_server(None));
    }

    #[test]
    fn the_project_cli_is_found_from_where_its_bin_is() {
        assert_eq!(
            cli_of_project_bin("/proj/node_modules/.bin/bsc").as_deref(),
            Some("/proj/node_modules/brighterscript/dist/cli.js")
        );
        // A project inside another package's `node_modules`.
        assert_eq!(
            cli_of_project_bin("/a/node_modules/b/node_modules/.bin/bsc").as_deref(),
            Some("/a/node_modules/b/node_modules/brighterscript/dist/cli.js")
        );
        assert_eq!(
            cli_of_project_bin(r"C:\proj\node_modules\.bin\bsc.cmd").as_deref(),
            Some(r"C:\proj\node_modules/brighterscript/dist/cli.js")
        );
        assert_eq!(cli_of_project_bin("/usr/local/bin/bsc"), None);
    }

    #[test]
    fn a_version_that_is_not_text_is_reported_not_ignored() {
        let settings = json!({ "extension": { "version": 0.73 } });
        let version = ExtensionSettings::from_lsp_settings(Some(&settings)).version;
        assert_eq!(version.as_deref(), Some("0.73"));
        assert!(!is_exact_version(&version.unwrap()));

        let settings = json!({ "extension": { "version": null } });
        assert_eq!(
            ExtensionSettings::from_lsp_settings(Some(&settings)).version,
            None
        );
    }

    #[test]
    fn user_settings_override_defaults() {
        let configuration = workspace_configuration(
            Some(json!({
                "brightscript": {"languageServer": {"logLevel": "info"}},
                "files": {"exclude": {}}
            })),
            false,
        );
        assert_eq!(
            configuration,
            json!({
                "brightscript": {"languageServer": {"enableThreading": true, "logLevel": "info"}},
                "files": {"exclude": {}}
            })
        );
    }

    #[test]
    fn threading_is_off_for_a_custom_binary() {
        let configuration = workspace_configuration(None, true);
        assert_eq!(
            configuration["brightscript"]["languageServer"]["enableThreading"],
            json!(false)
        );
    }

    #[test]
    fn extension_options_are_read_and_not_sent_to_the_server() {
        let settings = json!({"extension": {"useProjectServer": false, "version": "0.70.0"}});
        assert_eq!(
            ExtensionSettings::from_lsp_settings(Some(&settings)),
            ExtensionSettings {
                use_project_server: false,
                version: Some("0.70.0".to_string()),
            }
        );
        assert!(ExtensionSettings::from_lsp_settings(None).use_project_server);
        assert!(workspace_configuration(Some(settings), false)
            .get("extension")
            .is_none());
    }

    /// Both languages use the same grammar, so their query files and tasks
    /// are copies. Zed has no way to share them between language folders.
    #[test]
    fn both_languages_have_the_same_queries_and_tasks() {
        let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("languages");
        let mut compared = 0;
        for entry in fs::read_dir(languages.join("brightscript")).unwrap() {
            let name = entry.unwrap().file_name();
            if name == "config.toml" {
                continue;
            }
            let read = |language: &str| fs::read_to_string(languages.join(language).join(&name));
            assert_eq!(
                read("brightscript").unwrap(),
                read("brighterscript").unwrap_or_default(),
                "{name:?} differs between languages/brightscript and languages/brighterscript"
            );
            compared += 1;
        }
        assert!(
            compared >= 6,
            "expected the query files, found {compared} files"
        );
        assert_eq!(
            fs::read_dir(languages.join("brighterscript"))
                .unwrap()
                .count(),
            compared + 1
        );
    }

    /// An indent pattern of a language, as Zed reads it.
    fn indent_pattern(language: &str, name: &str) -> regex::Regex {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("languages")
            .join(language)
            .join("config.toml");
        let config = fs::read_to_string(path).unwrap();
        let value = config
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{name} = ")).map(str::to_string))
            .unwrap_or_else(|| panic!("{name} on one line"));
        // The value is a TOML basic string that only escapes `\\` and `"`,
        // which JSON reads the same way.
        let pattern: String = zed::serde_json::from_str(&value).unwrap();
        regex::Regex::new(&pattern).unwrap()
    }

    #[test]
    fn the_indent_pattern_opens_a_block_only_where_one_starts() {
        let opens_a_block = [
            "sub Main()",
            "if x then",
            "IF X THEN",
            "if x then ' note",
            "if x then ' it's a note",
            r#"if x = "it's" then"#,
            r#"if s = "a" and t = "b'c" then"#,
            r#"if x = "a""b'c" then"#,
            r#"else if x = "it's" then"#,
            "f = function()",
            "m.cb = sub()",
            r#"x = "it's" : f = function(a, b) as object"#,
        ];
        let does_not = [
            "if x then y = 1",
            r#"if x = "it's" then print "y""#,
            r#"if x = "a then"#,
            "x = 1 ' if y then",
            "' if x then",
            r#"print "if x then""#,
            "x = 1 ' f = function()",
            r#"print "sub()""#,
            "End If",
        ];
        for language in ["brightscript", "brighterscript"] {
            let pattern = indent_pattern(language, "increase_indent_pattern");
            for line in opens_a_block {
                assert!(
                    pattern.is_match(line),
                    "{language}: no indent after {line:?}"
                );
            }
            for line in does_not {
                assert!(!pattern.is_match(line), "{language}: indent after {line:?}");
            }
        }
    }

    /// indents.scm has no outdent for these lines: this pattern is all that
    /// moves an `else` back under its `if`.
    #[test]
    fn the_outdent_pattern_matches_lines_that_close_or_continue_a_block() {
        let outdents = [
            "else",
            "Else If x Then ' note",
            "elseif x then",
            "catch e",
            "#else",
            "#Else If debug",
            "#end if",
            "end if",
            "EndIf",
            "End Sub",
            "end function",
            "end for",
            "next",
            "Next i",
            "end while",
            "end try",
            "end class",
        ];
        let does_not = [
            "elsewhere()",
            "catchUp()",
            "nextItem = 1",
            "endpoint = 1",
            "if a then b() else c()",
            "x = 1 ' else",
        ];
        for language in ["brightscript", "brighterscript"] {
            let pattern = indent_pattern(language, "decrease_indent_pattern");
            for line in outdents {
                assert!(
                    pattern.is_match(line),
                    "{language}: no outdent for {line:?}"
                );
            }
            for line in does_not {
                assert!(!pattern.is_match(line), "{language}: outdent for {line:?}");
            }
        }
    }

    #[test]
    fn a_pinned_version_wins_over_the_project_server_unless_asked() {
        let pinned = json!({ "extension": { "version": "0.70.0" } });
        assert!(!ExtensionSettings::from_lsp_settings(Some(&pinned)).use_project_server);

        let both = json!({ "extension": { "version": "0.70.0", "useProjectServer": true } });
        assert!(ExtensionSettings::from_lsp_settings(Some(&both)).use_project_server);
    }
}
