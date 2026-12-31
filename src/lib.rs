use std::{collections::HashMap, env, fs, path::Path};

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

impl ExtensionSettings {
    fn from_lsp_settings(settings: Option<&Value>) -> Self {
        let extension = settings.and_then(|settings| settings.get(EXTENSION_SETTINGS_KEY));
        let option = |name: &str| extension.and_then(|extension| extension.get(name));
        let version = option("version")
            .and_then(Value::as_str)
            .map(str::to_string);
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
    /// The installed copy was checked against the latest version in this
    /// session, and no pinned version has been installed over it since.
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
            let version = match pinned_version {
                Some(version) => Some(version.to_string()),
                None => latest_version(language_server_id, cli_exists)?,
            };
            if let Some(version) = version {
                self.install(language_server_id, &version, pinned_version.is_some())?;
            }
            // All projects share one installed copy. After a pinned install,
            // a project without a pin has to check again.
            self.installed_is_latest = pinned_version.is_none();
        }
        absolute_work_dir_path(CLI_PATH)
    }

    /// Installs `version` unless that version is already there.
    fn install(
        &self,
        language_server_id: &zed::LanguageServerId,
        version: &str,
        pinned: bool,
    ) -> Result<()> {
        if self.installed_cli_exists()
            && zed::npm_package_installed_version(PACKAGE_NAME)?.as_deref() == Some(version)
        {
            return Ok(());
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
        }
        Ok(())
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

/// The project's own `brighterscript`, when it has one that can run as a
/// language server. Using it keeps the diagnostics in the editor the same as
/// the ones from the project's build.
fn project_cli_path(worktree: &zed::Worktree) -> Option<String> {
    let package_json = worktree.read_text_file(PACKAGE_JSON_PATH).ok()?;
    let package: Value = zed::serde_json::from_str(&package_json).ok()?;
    if !supports_lsp_flag(package.get("version")?.as_str()?) {
        return None;
    }
    Some(
        Path::new(&worktree.root_path())
            .join(CLI_PATH)
            .to_string_lossy()
            .to_string(),
    )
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

        // `lsp.brighterscript.binary.path` in the user's settings wins.
        if let Some(path) = binary.and_then(|binary| binary.path.clone()) {
            return Ok(zed::Command {
                command: path,
                args: binary
                    .and_then(|binary| binary.arguments.clone())
                    .unwrap_or_else(lsp_args),
                env,
            });
        }

        let extension_settings = ExtensionSettings::from_lsp_settings(
            settings
                .as_ref()
                .and_then(|settings| settings.settings.as_ref()),
        );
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

    /// `increase_indent_pattern` of a language, as Zed reads it.
    fn increase_indent_pattern(language: &str) -> regex::Regex {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("languages")
            .join(language)
            .join("config.toml");
        let config = fs::read_to_string(path).unwrap();
        let value = config
            .lines()
            .find_map(|line| line.strip_prefix("increase_indent_pattern = "))
            .expect("increase_indent_pattern on one line");
        // The value is a TOML basic string that only escapes `\\` and `"`,
        // which JSON reads the same way.
        let pattern: String = zed::serde_json::from_str(value).unwrap();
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
            let pattern = increase_indent_pattern(language);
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

    #[test]
    fn a_pinned_version_wins_over_the_project_server_unless_asked() {
        let pinned = json!({ "extension": { "version": "0.70.0" } });
        assert!(!ExtensionSettings::from_lsp_settings(Some(&pinned)).use_project_server);

        let both = json!({ "extension": { "version": "0.70.0", "useProjectServer": true } });
        assert!(ExtensionSettings::from_lsp_settings(Some(&both)).use_project_server);
    }
}
