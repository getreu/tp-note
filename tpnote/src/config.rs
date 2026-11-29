//! Sets configuration defaults, reads, and writes Tp-Note's configuration
//! file and exposes the configuration as `static` variable.
use crate::error::ConfigFileError;
use crate::error::ConfigFileWarnings;
use crate::settings::ARGS;
use crate::settings::ClapLevelFilter;
use crate::settings::DOC_PATH;
use crate::settings::ENV_VAR_TPNOTE_CONFIG;
use directories::ProjectDirs;
use parking_lot::RwLock;
use serde::Serialize;
use serde::{Deserialize, Deserializer};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::fs::File;
use std::io;
use std::mem;
use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::LazyLock;
use tera::Tera;
use toml::Value;
use tpnote_lib::config::EmbeddedContentErrorPolicy;
use tpnote_lib::config::LIB_CFG;
use tpnote_lib::config::LIB_CFG_RAW_FIELD_NAMES;
use tpnote_lib::config::LIB_CONFIG_DEFAULT_TOML;
use tpnote_lib::config::LibCfg;
use tpnote_lib::config::LocalLinkKind;
use tpnote_lib::config::TmplHtml;
use tpnote_lib::config_value::CfgVal;
use tpnote_lib::text_reader::read_as_string_with_crlf_suppression;

/// Set the minimum required configuration file version that is compatible with
/// this Tp-Note version.
///
/// Examples how to use this constant. Choose one of the following:
/// 1. Require some minimum version of the configuration file.
///    Abort if not satisfied.
///
///    ```no_run
///    const MIN_CONFIG_FILE_VERSION: Option<&'static str> = Some("1.5.1");
///    ```
///
/// 2. Require the configuration file to be of the same version as this binary.
///
///    ```no_run
///    const MIN_CONFIG_FILE_VERSION: Option<&'static str> = PKG_VERSION;
///    ```
///
/// 3. Disable minimum version check; all configuration file versions are
///    allowed.
///
///    ```no_run
///    const MIN_CONFIG_FILE_VERSION: Option<&'static str> = None;
///    ```
///
pub(crate) const MIN_CONFIG_FILE_VERSION: Option<&'static str> = PKG_VERSION;

/// Authors.
pub(crate) const AUTHOR: Option<&str> = option_env!("CARGO_PKG_AUTHORS");

/// Copyright.
pub(crate) const COPYRIGHT_FROM: &str = "2020";

/// Name of this executable (without the Windows `.exe` extension).
pub(crate) const CARGO_BIN_NAME: &str = env!("CARGO_BIN_NAME");

/// Use the version number defined in `../Cargo.toml`.
pub(crate) const PKG_VERSION: Option<&'static str> = option_env!("CARGO_PKG_VERSION");

/// Tp-Note's configuration file filename.
const CONFIG_FILENAME: &str = concat!(env!("CARGO_BIN_NAME"), ".toml");

/// Default configuration.
pub(crate) const GUI_CONFIG_DEFAULT_TOML: &str = include_str!("config_default.toml");

pub(crate) const DO_NOT_COMMENT_IF_LINE_STARTS_WITH: [&str; 3] = ["###", "[", "name ="];

/// Configuration data, deserialized from the configuration file.
#[derive(Debug, Serialize, Deserialize)]
pub struct Cfg {
    /// Whether this project configuration file fixes the document root
    /// here. Only meaningful in a project configuration file, i.e. one
    /// found while searching upward for the document root (cf. the
    /// CUSTOMIZATION section of the man page). Ignored everywhere else,
    /// hence read through `ProjectConfig` and not from here.
    #[serde(default = "default_true")]
    pub is_root_path_marker: bool,
    /// Whether to keep searching further up for additional parent
    /// configuration to merge underneath this file. Same restriction as
    /// `is_root_path_marker` above.
    #[serde(default)]
    pub merge_parent_config: bool,
    /// Version number of the configuration file as String -or- a text message
    /// explaining why we could not load the configuration file.
    pub version: String,
    #[serde(flatten)]
    pub extra_fields: HashMap<String, Value>,
    pub arg_default: ArgDefault,
    pub clipboard: Clipboard,
    /// External application launch commands. A project configuration file
    /// found by the upward search (cf. `ProjectPaths::walk_project_paths`)
    /// is never allowed to set this: `Cfg::from_files` strips `[app_args]`
    /// from any file tagged in `ProjectPaths::project_config_paths` before
    /// merging it.
    pub app_args: OsType<AppArgs>,
    pub viewer: Viewer,
    pub tmpl_html: TmplHtml,
}

/// The deserialization view of a project configuration file limited to the
/// two root-level directives it can set for the upward search (cf. the
/// CUSTOMIZATION section of the man page); every other key in the file is
/// irrelevant here and therefore ignored. Read on its own, before and
/// independently of the full configuration merge, as the search's outcome
/// decides which files that merge even gets to see.
#[derive(Debug, Deserialize)]
pub struct ProjectConfig {
    #[serde(default = "default_true")]
    pub is_root_path_marker: bool,
    #[serde(default)]
    pub merge_parent_config: bool,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            is_root_path_marker: true,
            merge_parent_config: false,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
/// The `OsType` selects operating system specific defaults at runtime.
pub struct OsType<T> {
    /// `#[cfg(all(target_family = "unix", not(target_os = "macos")))]`
    /// Currently this selects the following target operating systems:
    /// aix, android, dragonfly, emscripten, espidf, freebsd, fuchsia, haiku,
    /// horizon, illumos, ios, l4re, linux, netbsd, nto, openbsd, redox,
    /// solaris, tvos, unknown, vita, vxworks, wasi, watchos.
    pub unix: T,
    /// `#[cfg(target_family = "windows")]`
    pub windows: T,
    /// `#[cfg(all(target_family = "unix", target_os = "macos"))]`
    pub macos: T,
}

/// Command line arguments, deserialized form configuration file.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgDefault {
    pub debug: ClapLevelFilter,
    pub edit: bool,
    #[serde(deserialize_with = "deserialize_empty_string_as_none")]
    pub force_lang: Option<String>,
    pub no_filename_sync: bool,
    pub popup: bool,
    pub scheme: String,
    pub tty: bool,
    pub add_header: bool,
    pub export_link_rewriting: LocalLinkKind,
}

/// Default values for command line arguments.
impl ::std::default::Default for ArgDefault {
    fn default() -> Self {
        ArgDefault {
            debug: ClapLevelFilter::Error,
            edit: false,
            force_lang: None,
            no_filename_sync: false,
            popup: false,
            scheme: "default".to_string(),
            tty: false,
            add_header: true,
            export_link_rewriting: LocalLinkKind::default(),
        }
    }
}

/// Configuration of clipboard behavior, deserialized from the configuration
/// file.
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Clipboard {
    pub read_enabled: bool,
    pub empty_enabled: bool,
}

/// Arguments lists for invoking external applications, deserialized from the
/// configuration file.
#[derive(Debug, Serialize, Deserialize, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AppArgs {
    pub browser: Vec<Vec<String>>,
    pub editor: Vec<Vec<String>>,
    pub editor_console: Vec<Vec<String>>,
}

/// How the viewer restricts access to the OS user running Tp-Note
/// (`viewer.same_user_policy`). On a multi-user machine the loopback port is
/// reachable by every logged-in user; this check rejects connections whose
/// owning process belongs to a different OS user. It is best-effort
/// defense-in-depth (the connection→user lookup can be inconclusive), so the
/// policy decides whether to enforce at all.
/// Deserialized from a PascalCase TOML string (`"Off"`/`"Enforce"`),
/// mirroring `LocalLinkKind`.
///
/// Declared whether or not the `same-user-policy` feature is compiled in.
/// `config_default.toml` is one file serving every feature combination and
/// names this key unconditionally, and `Viewer` denies unknown fields, so a
/// build without the feature has to be able to parse it. Such a build then
/// ignores the setting: the check it governs is what the feature gates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SameUserPolicy {
    /// No user check — serve any local process (previous behaviour).
    Off,
    /// Serve only a peer proven to be the same OS user; refuse everything else
    /// (fail-closed). A peer proven to belong to a *different* user **and** a
    /// peer whose user cannot be determined (sandbox / network namespace,
    /// lookup race, platform privilege limits — the common case for a foreign
    /// user on Linux, where a non-root viewer cannot resolve another user's
    /// process) are both refused. This is the default and the safest posture.
    /// The cost is that a legitimate client whose user cannot be resolved (a
    /// sandboxed browser) is refused; such a user is shown a page explaining
    /// how to disable the check (`Off`).
    #[default]
    Enforce,
}

/// Configuration data for the viewer feature, deserialized from the
/// configuration file.
///
/// CAUTION: for `session_binding_cookie` the derived `Default` (`false`,
/// protection off) does not match the shipped `config_default.toml` (`true`);
/// `same_user_policy` derives its `#[default]` variant `Enforce`, matching the
/// shipped default. `CFG` is always built from `config_default.toml`, not
/// `Viewer::default()`, but keep this in mind before calling
/// `Viewer::default()` elsewhere.
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Viewer {
    pub startup_delay: isize,
    pub missing_header_disables: bool,
    pub notify_period: u64,
    pub tcp_connections_max: usize,
    pub served_mime_types: Vec<(String, String)>,
    pub displayed_tpnote_count_max: usize,
    pub session_binding_cookie: bool,
    /// Read only where the `same-user-policy` feature is compiled in, parsed
    /// everywhere; cf. `SameUserPolicy`.
    pub same_user_policy: SameUserPolicy,
}

/// When no configuration file is found, defaults are set here from built-in
/// constants. These defaults are then serialized into a newly created
/// configuration file on disk.
impl ::std::default::Default for Cfg {
    fn default() -> Self {
        // Make sure that we parse the `LIB_CONFIG_DEFAULT_TOML` first.
        LazyLock::force(&LIB_CFG);

        toml::from_str(&Cfg::default_as_toml()).expect(
            "Error in default configuration in source file:\n\
                 `tpnote/src/config_default.toml`",
        )
    }
}

impl Cfg {
    /// Emits the default configuration as TOML string with comments.
    ///
    /// TOML has no syntax to "close" a table and return to the root, so every
    /// root-level scalar must come before the first table header. As both
    /// default TOML constants start with root-level scalars of their own
    /// (`LIB_CONFIG_DEFAULT_TOML` with `scheme_sync_default`,
    /// `GUI_CONFIG_DEFAULT_TOML` with `is_root_path_marker` and
    /// `merge_parent_config`), simply concatenating the two would bury the
    /// second one's scalars inside the first one's last table. Therefore both
    /// are split at their first table header and their leading scalars are
    /// grouped up front, ahead of all tables.
    #[inline]
    fn default_as_toml() -> String {
        let (lib_scalars, lib_tables) = Self::split_before_first_table(LIB_CONFIG_DEFAULT_TOML);
        let (gui_scalars, gui_tables) = Self::split_before_first_table(GUI_CONFIG_DEFAULT_TOML);

        let config_default_toml = format!(
            "version = \"{}\"\n\n\
             {}{}\
             {}\n\n{}",
            PKG_VERSION.unwrap_or_default(),
            lib_scalars,
            gui_scalars,
            lib_tables,
            gui_tables
        );

        config_default_toml
    }

    /// Splits `toml` in two right before its first table header, i.e. its
    /// first line starting with `[`. Comment lines immediately preceding that
    /// header document it and therefore stay with the second part. The first
    /// part holds only root-level scalars (and their comments), so another
    /// table can be inserted in between.
    #[inline]
    fn split_before_first_table(toml: &str) -> (&str, &str) {
        // Where the comment block the current line belongs to starts, if any.
        let mut comment_block = None;
        let mut offset = 0;
        for line in toml.split_inclusive('\n') {
            if line.starts_with('[') {
                return toml.split_at(comment_block.unwrap_or(offset));
            } else if line.starts_with('#') {
                comment_block.get_or_insert(offset);
            } else {
                // A blank line or a scalar ends the comment block, if any.
                comment_block = None;
            }
            offset += line.len();
        }
        (toml, "")
    }

    /// Checks whether `cfg_val` deserializes into a valid, fully specified
    /// configuration, without mutating any global state (in particular,
    /// without touching `LIB_CFG`). Used to decide, one file at a time,
    /// whether merging a candidate configuration layer keeps the
    /// accumulated result usable.
    fn validate(cfg_val: &CfgVal) -> Result<(), ConfigFileError> {
        LibCfg::try_from(cfg_val.clone())?;
        let cfg: Cfg = cfg_val.clone().to_value().try_into()?;
        let unused: Vec<String> = cfg
            .extra_fields
            .into_keys()
            .filter(|k| !LIB_CFG_RAW_FIELD_NAMES.contains(&k.as_str()))
            .collect();
        if !unused.is_empty() {
            return Err(ConfigFileError::ConfigFileUnkownFieldName { error: unused });
        }
        Ok(())
    }

    /// Parse the configuration file if it exists. Otherwise write one with
    /// default values. The second element of the returned tuple holds one
    /// message per configuration file that had to be skipped (cf. the
    /// comment on `CFG_FILE_WARNINGS`).
    #[inline]
    fn from_files(
        config_paths: &[PathBuf],
        project_config_paths: &[PathBuf],
    ) -> Result<(Cfg, ConfigFileWarnings), ConfigFileError> {
        // Runs through all strings and renders config values as templates.
        // No variables are set in this context. But you can use environment
        // variables in templates: e.g.:
        //    `{{ get_env(name="username", default="unknown-user" )}}`.
        fn render_tmpl(var: &mut [Vec<String>]) {
            var.iter_mut().for_each(|i| {
                i.iter_mut().for_each(|arg| {
                    let new_arg = Tera::default()
                        .render_str(arg, &tera::Context::new(), false)
                        .unwrap_or_default()
                        .to_string();
                    let _ = mem::replace(arg, new_arg);
                })
            })
        }

        //
        // `from_files()` start
        let mut base_config = CfgVal::from_str(GUI_CONFIG_DEFAULT_TOML)?;
        base_config.extend(CfgVal::from_str(LIB_CONFIG_DEFAULT_TOML)?);
        base_config.insert(
            "version".to_string(),
            Value::String(PKG_VERSION.unwrap_or_default().to_string()),
        );

        // Merge all config files from various locations. Each file is
        // applied one at a time and only kept if the result still parses
        // into a valid configuration; a broken file (invalid TOML, wrong
        // types, unknown keys) is skipped with a warning instead of
        // discarding every other successfully loaded layer. This matters
        // most for the project configuration file chain
        // (`merge_parent_config`), where the number of files merged can
        // grow with the depth of the search.
        let mut cfg_val = base_config;
        let mut warnings: ConfigFileWarnings = Vec::new();
        for path in config_paths {
            let Ok(reader) = File::open(path) else {
                continue;
            };
            let parsed = read_as_string_with_crlf_suppression(reader)
                .map_err(ConfigFileError::from)
                .and_then(|config| {
                    toml::from_str::<CfgVal>(&config).map_err(ConfigFileError::from)
                });

            let file_val = match parsed {
                Ok(v) => v,
                Err(e) => {
                    warnings.push(ConfigFileError::ConfigFileSkipped {
                        path: path.clone(),
                        error: e.to_string(),
                    });
                    continue;
                }
            };

            // Project configuration files (found by walking upward from the
            // note's directory) must not be able to set `[app_args]`: such a
            // file can live in a directory the user does not control, and
            // `app_args.*.{editor,editor_console,browser}` become the argv of
            // a `Command::new()` call with zero sanitization (cf.
            // `file_editor::launch_editor()`,
            // `web_browser::launch_listed_browser()`).
            let file_val = if project_config_paths.contains(path) {
                let mut v = file_val.to_value();
                // A `-C`-generated config file always has an `app_args` key
                // (its table headers are never commented out, only the
                // key/value lines under them are), so mere key presence
                // would false-positive on an entirely default, harmless
                // file. Only warn when it actually overrides something.
                let removed_app_args = match v {
                    Value::Table(ref mut map) => map.remove("app_args"),
                    _ => None,
                };
                let had_app_args = removed_app_args.is_some_and(|val| {
                    val.try_into::<OsType<AppArgs>>()
                        .map(|a| a != OsType::<AppArgs>::default())
                        .unwrap_or(true)
                });
                if had_app_args {
                    warnings.push(ConfigFileError::ConfigFileAppArgsIgnored {
                        path: path.clone(),
                    });
                }
                v.try_into::<CfgVal>()
                    .expect("removing a key cannot invalidate already-valid TOML")
            } else {
                file_val
            };

            let candidate = cfg_val.clone().merge(file_val);
            match Self::validate(&candidate) {
                Ok(()) => cfg_val = candidate,
                Err(e) => warnings.push(ConfigFileError::ConfigFileSkipped {
                    path: path.clone(),
                    error: format!("The merged configuration would be invalid:\n{e}"),
                }),
            }
        }
        // We cannot he logger here, it is too early.
        if ARGS.debug == Some(ClapLevelFilter::Trace) && ARGS.batch && ARGS.version {
            println!(
                "*** Merged configuration from all config files:\n\n{:#?}",
                cfg_val
            );
        }

        // Parse Values into the `lib_cfg`.
        let lib_cfg = LibCfg::try_from(cfg_val.clone())?;
        {
            // Copy the `lib_cfg` into `LIB_CFG`.
            let mut c = LIB_CFG.write();
            *c = lib_cfg; // Release lock.

            // In batch export (`-x` together with `-b`) a broken embedded
            // renderer (Mermaid diagram or LaTeX formula) must fail the pipeline
            // rather than emit an error box into a published file. Force the
            // exporter policy to `HardError`, overriding the configured value.
            if ARGS.export.is_some() && ARGS.batch {
                c.tmpl_html.exporter_embedded_content_error_policy =
                    EmbeddedContentErrorPolicy::HardError;
            }

            // We cannot use the logger here, it is too early.
            if ARGS.debug == Some(ClapLevelFilter::Trace) && ARGS.batch && ARGS.version {
                println!(
                    "\n\n\n\n\n*** Configuration part 1 after merging \
                    `scheme`s into copies of `base_scheme`:\
                    \n\n{:#?}\
                    \n\n\n\n\n",
                    *c
                );
            }
        } // Release lock.

        //
        // Parse the result into the struct `Cfg`.
        let mut cfg: Cfg = cfg_val.to_value().try_into()?;

        // Collect unused field names.
        // We know that all keys collected in `extra_fields` must be
        // top level keys in `LIB_CFG`.
        let unused: Vec<String> = cfg
            .extra_fields
            .into_keys()
            .filter(|k| !LIB_CFG_RAW_FIELD_NAMES.contains(&k.as_str()))
            .collect::<Vec<String>>();
        if !unused.is_empty() {
            return Err(ConfigFileError::ConfigFileUnkownFieldName { error: unused });
        };

        // Remove already processed items.
        cfg.extra_fields = HashMap::new();

        // Fill in potential templates.
        render_tmpl(&mut cfg.app_args.unix.browser);
        render_tmpl(&mut cfg.app_args.unix.editor);
        render_tmpl(&mut cfg.app_args.unix.editor_console);

        render_tmpl(&mut cfg.app_args.windows.browser);
        render_tmpl(&mut cfg.app_args.windows.editor);
        render_tmpl(&mut cfg.app_args.windows.editor_console);

        render_tmpl(&mut cfg.app_args.macos.browser);
        render_tmpl(&mut cfg.app_args.macos.editor);
        render_tmpl(&mut cfg.app_args.macos.editor_console);

        let cfg = cfg; // Freeze.

        // We cannot use the logger here, it is too early.
        if ARGS.debug == Some(ClapLevelFilter::Trace) && ARGS.batch && ARGS.version {
            println!(
                "\n\n\n\n\n*** Configuration part 2 after applied templates:\
                \n\n{:#?}\
                \n\n\n\n\n",
                cfg
            );
        }
        // First check passed.
        Ok((cfg, warnings))
    }

    /// Writes the default configuration to `Path` or to `stdout` if
    /// `config_path == -`.
    pub(crate) fn write_default_to_file_or_stdout(
        config_path: &Path,
    ) -> Result<(), ConfigFileError> {
        // These must live longer than `readable`, and thus are declared first:
        let (mut stdout_write, mut file_write);
        // On-Stack Dynamic Dispatch:
        let writeable: &mut dyn io::Write = if config_path == Path::new("-") {
            stdout_write = io::stdout();
            &mut stdout_write
        } else {
            fs::create_dir_all(config_path.parent().unwrap_or_else(|| Path::new("")))?;
            file_write = File::create(config_path)?;
            &mut file_write
        };

        let mut commented = String::new();
        for l in Self::default_as_toml().lines() {
            if l.is_empty() {
                commented.push('\n');
            } else if DO_NOT_COMMENT_IF_LINE_STARTS_WITH
                .iter()
                .all(|&token| !l.starts_with(token))
            {
                commented.push_str("# ");
                commented.push_str(l);
                commented.push('\n');
            } else {
                commented.push_str(l);
                commented.push('\n');
            }
        }
        writeable.write_all(commented.as_bytes())?;
        Ok(())
    }
}

/// Reads and parses the configuration file "tpnote.toml". An alternative
/// filename (optionally with absolute path) can be given on the command
/// line with "--config".
pub static CFG: LazyLock<Cfg> = LazyLock::new(|| {
    let (cfg, warnings) = Cfg::from_files(
        &PROJECT_PATHS.config_paths,
        &PROJECT_PATHS.project_config_paths,
    )
    .unwrap_or_else(|e| {
        // Remember that something went wrong.
        let mut cfg_file_loading = CFG_FILE_LOADING.write();
        *cfg_file_loading = Err(e);

        // As we could not load the configuration file, we will use
        // the default configuration.
        (Cfg::default(), Vec::new())
    });
    *CFG_FILE_WARNINGS.write() = warnings;
    cfg
});

/// Variable indicating with `Err` if the loading of the configuration file
/// went wrong.
pub static CFG_FILE_LOADING: LazyLock<RwLock<Result<(), ConfigFileError>>> =
    LazyLock::new(|| RwLock::new(Ok(())));

/// One message per configuration file that `Cfg::from_files()` skipped
/// because it was invalid on its own, or made the merged result invalid.
/// Populated too early to be logged directly (cf. the comment in
/// `Cfg::from_files()`); `main()` logs these with `log::warn!()` once the
/// logger's level filter is in its final state.
pub static CFG_FILE_WARNINGS: LazyLock<RwLock<ConfigFileWarnings>> =
    LazyLock::new(|| RwLock::new(Vec::new()));

/// The appearance of a file with this filename marks the position of the
/// document root (cf. `ProjectPaths::walk_project_paths()`).
const FILENAME_ROOT_PATH_MARKER: &str = "tpnote.toml";

/// The document root together with the two path lists derived from the
/// single upward project configuration file search for `DOC_PATH`'s
/// directory. The
/// climb (and the reading and parsing of every candidate's
/// `ProjectConfig` directives) only ever runs once per process; `ROOT_PATH`
/// and every other consumer of the config/searched path lists reads from
/// this one static. If `DOC_PATH` is unavailable, `root_path` is empty and
/// both path lists collapse to just the fixed candidates and the command
/// line override; `workflow::run()` fails on that same condition before any
/// of them is ever consulted.
pub(crate) struct ProjectPaths {
    /// The document root: the directory where the upward search for a
    /// project configuration file stopped (cf. the CUSTOMIZATION section
    /// of the man page).
    pub(crate) root_path: PathBuf,
    /// Every configuration file that actually gets merged: the fixed
    /// per-platform candidates, then every project configuration file that
    /// was actually found walking up from the note's directory (farthest
    /// first, closest last, so the closest one takes precedence when
    /// merged), then the command line override.
    pub(crate) config_paths: Vec<PathBuf>,
    /// Like `config_paths`, but the project portion additionally lists
    /// every ancestor directory the upward search considered, whether or
    /// not it held a `tpnote.toml` file. Used only for `--version`'s
    /// `searched_config_file_paths`; never for merging, since most of
    /// these entries do not exist on disk.
    pub(crate) searched_paths: Vec<PathBuf>,
    /// The subset of `config_paths` that came from `config_chain` in
    /// `walk_project_paths()`: project configuration files actually found
    /// walking upward from the note's directory, as opposed to the fixed
    /// system/user locations or the `--config` override. `Cfg::from_files`
    /// uses this to know which files must not be allowed to set
    /// `[app_args]` (security: cf. the CUSTOMIZATION section of the man
    /// page).
    pub(crate) project_config_paths: Vec<PathBuf>,
}

impl ProjectPaths {
    /// Walks upward from `dir_path` collecting every ancestor directory that
    /// contains a `FILENAME_ROOT_PATH_MARKER` file, then decides, file by
    /// file starting from the closest, where the document root lies and how
    /// far the search for additional configuration extends.
    ///
    /// Returns `(root_path, config_chain, searched_chain)`, both `config_chain`
    /// and `searched_chain` ordered farthest first, closest last, ready to be
    /// merged with lower-precedence layers applied first.
    ///
    /// * `root_path` is fixed at the first project configuration file
    ///   (closest to farthest) whose `is_root_path_marker` is `true` or
    ///   absent -- the default, chosen for every such file written before
    ///   this option existed. If none of them declares itself the root,
    ///   `root_path` falls back to the filesystem root, matching the
    ///   behavior when no project configuration file exists at all.
    /// * The search for additional configuration files continues past a
    ///   given project configuration file only if that file's own
    ///   `merge_parent_config` is `true`. The first one (again, closest to
    ///   farthest) that leaves it at the default `false` ends the search;
    ///   `root_path` is unaffected by how far this search extends.
    /// * `config_chain` only lists the project configuration files that were
    ///   actually found (and are thus merged into the configuration);
    ///   `searched_chain` lists every candidate path this search considered,
    ///   including ancestor directories that turned out to hold none.
    ///   `searched_chain` is only ever assembled into
    ///   `ProjectPaths::searched_paths` for reporting (cf. `--version`'s
    ///   `searched_config_file_paths`) -- it must never be used for merging,
    ///   since most of its entries do not exist.
    fn walk_project_paths(dir_path: &Path) -> (PathBuf, Vec<PathBuf>, Vec<PathBuf>) {
        let mut fallback_root = dir_path;
        let mut root_path: Option<PathBuf> = None;
        let mut config_chain: Vec<PathBuf> = Vec::new();
        let mut searched_chain: Vec<PathBuf> = Vec::new();

        for anc in dir_path.ancestors() {
            fallback_root = anc;
            let project_config = anc.join(FILENAME_ROOT_PATH_MARKER);
            searched_chain.push(project_config.clone());
            if !project_config.is_file() {
                continue;
            }

            // A conscious choice: if this file can't be read or parsed, fall
            // back to the defaults (fix the root here, do not extend the search)
            // instead of treating it as absent. Excluding it here would let the
            // search continue past it, silently widening the document root --
            // and thus the viewer's security boundary -- past a directory the
            // user never asked to expose, just because of a typo. The file is
            // still handed on to the full configuration merge below, which
            // parses it independently and reports it via `ConfigFileWarnings`
            // if it is indeed broken -- so the failure is surfaced, not hidden,
            // without ever widening the boundary to compensate for it.
            let flags = fs::read_to_string(&project_config)
                .ok()
                .and_then(|s| toml::from_str::<ProjectConfig>(&s).ok())
                .unwrap_or_default();

            config_chain.push(project_config.clone());

            if root_path.is_none() && flags.is_root_path_marker {
                root_path = project_config.parent().map(Path::to_path_buf);
            }

            if !flags.merge_parent_config {
                break;
            }
        }

        let root_path = root_path.unwrap_or_else(|| fallback_root.to_owned());

        // Farthest first, closest last: closest overrides on merge.
        config_chain.reverse();
        searched_chain.reverse();

        (root_path, config_chain, searched_chain)
    }

    /// Every configuration file that is *not* a project configuration file:
    /// the system wide location, the user's own, and the command line
    /// override. Unlike a project configuration file, none of these can be
    /// dropped into a directory the user does not control, so none of them
    /// is subject to the `[app_args]` restriction `Cfg::from_files()`
    /// applies (cf. `ProjectPaths::project_config_paths`).
    fn fixed_config_paths() -> Vec<PathBuf> {
        Self::fixed_config_paths_from(
            env::var(ENV_VAR_TPNOTE_CONFIG).ok().as_deref(),
            ARGS.config.as_deref(),
        )
    }

    /// The pure core of `fixed_config_paths()`. The two values that come
    /// from the process environment are passed in, so that a test can
    /// exercise the `TPNOTE_CONFIG` and `--config` cases, which are
    /// otherwise unreachable: `ARGS` is parsed once from the real argv.
    ///
    /// Ordered by ascending precedence, except that the command line
    /// override -- the last element, if any -- outranks even a project
    /// configuration file and is therefore appended after the project chain
    /// by `assemble_config_paths()`.
    fn fixed_config_paths_from(
        env_config: Option<&str>,
        commandline_path: Option<&str>,
    ) -> Vec<PathBuf> {
        let mut config_path: Vec<PathBuf> = vec![];

        #[cfg(unix)]
        config_path.push(PathBuf::from("/etc/tpnote/tpnote.toml"));

        // The user's configuration file. Its location can be overridden with
        // the environment variable, in which case the standard per-platform
        // location below is not consulted.
        if let Some(env_config) = env_config {
            config_path.push(PathBuf::from(env_config));
        } else if let Some(usr_config) = ProjectDirs::from("rs", "", CARGO_BIN_NAME) {
            let mut config = PathBuf::from(usr_config.config_dir());
            config.push(Path::new(CONFIG_FILENAME));
            config_path.push(config);
        };

        if let Some(commandline_path) = commandline_path {
            // Config path comes from command line.
            config_path.push(PathBuf::from(commandline_path));
        };

        config_path
    }

    /// Assembles the fixed per-platform candidate locations and the command
    /// line override around `project_config_chain`, the project
    /// configuration file portion of the path list. Called twice while
    /// building `ProjectPaths`:
    /// once for the files that were actually found
    /// (`ProjectPaths::config_paths`, used for merging), once for every
    /// candidate the upward search considered
    /// (`ProjectPaths::searched_paths`, used only for reporting).
    ///
    /// No path appears twice in the result. The upward search can perfectly
    /// well climb through the very directory a fixed candidate lives in --
    /// running Tp-Note inside `~/.config/tpnote` is enough -- and merging,
    /// parsing, and reporting the errors of one and the same file twice
    /// gains nothing while duplicating every warning that file produces.
    fn assemble_config_paths(project_config_chain: &[PathBuf]) -> Vec<PathBuf> {
        // Appended only after the project chain, as it outranks it.
        let commandline_path = ARGS.config.as_ref().map(PathBuf::from);

        let mut config_path: Vec<PathBuf> = Self::fixed_config_paths()
            .into_iter()
            .filter(|p| Some(p) != commandline_path.as_ref())
            .collect();

        for path in project_config_chain {
            if !config_path.contains(path) && Some(path) != commandline_path.as_ref() {
                config_path.push(path.clone());
            }
        }

        if let Some(commandline_path) = commandline_path {
            config_path.push(commandline_path);
        }

        config_path
    }

    /// The project configuration file portion of `config_paths`: the subset
    /// of `config_chain` that `Cfg::from_files()` must not allow to set
    /// `[app_args]`.
    ///
    /// A path that is also one of `fixed_config_paths()` is excluded: the
    /// user did name that file as their configuration file, so the fact
    /// that the upward search happened to climb through its directory as
    /// well must not downgrade the trust it is given -- otherwise merely
    /// running Tp-Note inside `~/.config/tpnote` would silently drop the
    /// user's own `[app_args]`.
    ///
    /// This cannot be turned into a way around the restriction: a chain
    /// entry is always `<ancestor of the note's directory>/tpnote.toml`, so
    /// matching one of the fixed paths means writing into `/etc/tpnote`
    /// (root), writing into the user's own configuration directory, or
    /// naming the file with `--config` -- in each case the writer already
    /// holds the power the restriction exists to withhold. The comparison
    /// is textual, not canonicalized, which fails closed: an unrecognized
    /// spelling of the same file stays restricted.
    fn project_config_paths(config_chain: &[PathBuf]) -> Vec<PathBuf> {
        let fixed = Self::fixed_config_paths();
        config_chain
            .iter()
            .filter(|p| !fixed.contains(p))
            .cloned()
            .collect()
    }

    /// Builds `PROJECT_PATHS`: runs the upward project configuration file
    /// search for
    /// `DOC_PATH`'s directory (if `DOC_PATH` is available) and assembles the
    /// resulting root path and the two config-path lists around it.
    fn new() -> Self {
        let Ok(doc_path) = DOC_PATH.as_deref() else {
            return ProjectPaths {
                root_path: PathBuf::new(),
                config_paths: ProjectPaths::assemble_config_paths(&[]),
                searched_paths: ProjectPaths::assemble_config_paths(&[]),
                project_config_paths: Vec::new(),
            };
        };
        let dir_path = if doc_path.is_dir() {
            doc_path.to_path_buf()
        } else {
            doc_path
                .parent()
                .unwrap_or_else(|| Path::new("./"))
                .to_path_buf()
        };
        let (root_path, config_chain, searched_chain) =
            ProjectPaths::walk_project_paths(&dir_path);
        ProjectPaths {
            root_path,
            config_paths: ProjectPaths::assemble_config_paths(&config_chain),
            searched_paths: ProjectPaths::assemble_config_paths(&searched_chain),
            project_config_paths: ProjectPaths::project_config_paths(&config_chain),
        }
    }
}

pub(crate) static PROJECT_PATHS: LazyLock<ProjectPaths> = LazyLock::new(ProjectPaths::new);

/// The document root: the directory where the upward search for a
/// project configuration file stopped (cf. the CUSTOMIZATION section of
/// the man page). Passed into `WorkflowBuilder::new()` and `Context::from()` so
/// they do not need to repeat the search `PROJECT_PATHS` already performed
/// for the same directory.
pub static ROOT_PATH: LazyLock<PathBuf> = LazyLock::new(|| PROJECT_PATHS.root_path.clone());

fn deserialize_empty_string_as_none<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    if s.is_empty() { Ok(None) } else { Ok(Some(s)) }
}

#[cfg(test)]
mod tests {
    use tpnote_lib::config::LIB_CFG;

    use super::Cfg;
    use super::ProjectPaths;
    use super::SameUserPolicy;
    use std::collections::HashSet;
    use std::env::temp_dir;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Mutex;

    /// Serializes every test that calls `Cfg::from_files()`.
    ///
    /// `from_files()` publishes its result into the global `LIB_CFG`, and
    /// `test_cfg_from_file` asserts on `LIB_CFG` right after calling it.
    /// The harness runs these tests on parallel threads, so without this
    /// lock another test's `from_files()` can land between that call and
    /// the assertion and swap the configuration out from underneath it.
    /// That the shorter tests currently finish before the longest one
    /// reaches its `LIB_CFG` block is luck, not design -- it would stop
    /// holding the moment a fourth test or a slower machine shifted the
    /// timing.
    ///
    /// Poisoning is ignored on purpose: a failed assertion in one test must
    /// surface as that test's own failure, not as a poison error in every
    /// other test that would mask it.
    static CFG_TEST_LOCK: Mutex<()> = Mutex::new(());

    /// A directory below `temp_dir()` holding one test's configuration file
    /// fixtures. Call `remove()` at the end of the test: nothing must be
    /// left behind for a later Tp-Note run to stumble over, since a stray
    /// `tpnote.toml` in the temporary directory is a project configuration
    /// file as far as the upward search is concerned, and would be merged
    /// into the configuration of any note file below it.
    ///
    /// Deliberately not a `Drop` guard: when an assertion fails the
    /// fixtures should survive, so that the file that produced the failure
    /// can still be looked at. `new()` clears the directory on the way in,
    /// so the next run starts clean regardless.
    ///
    /// Each test passes its own name, so that tests running in parallel in
    /// this binary neither share nor delete each other's fixtures.
    struct TmpDir(PathBuf);

    impl TmpDir {
        fn new(test_name: &str) -> Self {
            let path = temp_dir().join(test_name);
            // Left over from an earlier run that failed (cf. above).
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        /// Writes `content` to `name` below this directory and returns the
        /// path, ready to be handed to `Cfg::from_files()`.
        fn write(&self, name: &str, content: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, content.as_bytes()).unwrap();
            path
        }

        /// Creates a subdirectory, for fixtures that must sit in a
        /// directory of their own.
        fn subdir(&self, name: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir_all(&path).unwrap();
            path
        }

        /// Discards every fixture. Consumes the directory, so nothing can
        /// reach for a fixture afterwards.
        fn remove(self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn test_cfg_from_file() {
        let _serialized = CFG_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = TmpDir::new("tpnote-test-cfg-from-file");

        //
        // Prepare test: some mini config file.
        let raw = "\
        [arg_default]
        scheme = 'zettel'
        ";
        let userconfig = tmp.write("scheme.toml", raw);

        let (cfg, _warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
        assert_eq!(cfg.arg_default.scheme, "zettel");
        // A user config lacking the key inherits the built-in default `true`.
        assert!(cfg.viewer.session_binding_cookie);

        //
        // Prepare test: create existing note.
        let raw = "\
        [viewer]
        served_mime_types = [ ['abc', 'abc/text'], ]
        ";
        let userconfig = tmp.write("mime-types.toml", raw);

        let (cfg, _warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
        assert_eq!(cfg.viewer.served_mime_types.len(), 1);
        assert_eq!(cfg.viewer.served_mime_types[0].0, "abc");

        //
        // Prepare test: the session binding can be disabled.
        let raw = "\
        [viewer]
        session_binding_cookie = false
        ";
        let userconfig = tmp.write("session-binding.toml", raw);

        let (cfg, _warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
        assert!(!cfg.viewer.session_binding_cookie);

        //
        // Prepare test: `same_user_policy` defaults to `Enforce` and parses.
        // Not gated on the feature: parsing the key is what every build must
        // do, the shipped defaults naming it unconditionally.
        {
            let userconfig = tmp.write("same-user-default.toml", "");
            let (cfg, _warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
            assert_eq!(cfg.viewer.same_user_policy, SameUserPolicy::Enforce);

            let raw = "\
            [viewer]
            same_user_policy = \"Off\"
            ";
            let userconfig = tmp.write("same-user-off.toml", raw);
            let (cfg, _warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
            assert_eq!(cfg.viewer.same_user_policy, SameUserPolicy::Off);

            // The dropped `Warn` value no longer aborts the whole load: the
            // offending file is skipped with a warning and the built-in
            // default is used instead.
            let raw = "\
            [viewer]
            same_user_policy = \"Warn\"
            ";
            let userconfig = tmp.write("same-user-warn.toml", raw);
            let (cfg, _warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
            assert_eq!(cfg.viewer.same_user_policy, SameUserPolicy::Enforce);

            // Likewise for an invalid enum string.
            let raw = "\
            [viewer]
            same_user_policy = \"bogus\"
            ";
            let userconfig = tmp.write("same-user-bogus.toml", raw);
            let (cfg, _warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
            assert_eq!(cfg.viewer.same_user_policy, SameUserPolicy::Enforce);
        }

        //
        // Prepare test: an unknown top level key no longer aborts the whole
        // load either; the file is skipped with a warning.
        let raw = "\
        unknown_field_name = 'aha'
        ";
        let userconfig = tmp.write("unknown-field.toml", raw);

        // No longer an error: the file is skipped, defaults apply.
        let (_cfg, warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
        assert_eq!(warnings.len(), 1);

        //
        // Prepare test: one bad file among several does not discard the
        // others -- the good ones still take effect. The skip is not
        // silent: it is reported back in the returned warning list, which
        // `main()` logs once the logger's filter allows it through (cf.
        // `CFG_FILE_WARNINGS`).
        let good_config = tmp.write("good.toml", "[arg_default]\nscheme = 'zettel'\n");
        let bad_config = tmp.write("bad.toml", "unknown_field_name = 'aha'\n");

        let (cfg, warnings) = Cfg::from_files(&[good_config, bad_config.clone()], &[]).unwrap();
        assert_eq!(cfg.arg_default.scheme, "zettel");
        assert_eq!(warnings.len(), 1);
        assert!(
            warnings[0]
                .to_string()
                .contains(&bad_config.display().to_string())
        );

        //
        // Prepare test: create existing note.
        let raw = "\
        [[scheme]]
        name = 'default'
        [scheme.filename]
        sort_tag.separator = '---'
        [scheme.tmpl]
        fm_var.localization = [ ['fm_foo', 'foofoo'], ]
        ";
        let userconfig = tmp.write("scheme-localization.toml", raw);

        let (_cfg, _warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
        {
            let lib_cfg = LIB_CFG.read();
            // The variables come from the `./config_default.toml` `zettel`
            // scheme:
            assert_eq!(lib_cfg.scheme.len(), 2);
            let zidx = lib_cfg.scheme_idx("zettel").unwrap();
            assert_eq!(lib_cfg.scheme[zidx].name, "zettel");
            // This variable is defined in the `zettel` scheme in
            // `./config_default.toml`:
            assert_eq!(lib_cfg.scheme[zidx].filename.sort_tag.separator, "--");
            // This variables are inherited from the `base_scheme` in
            // `./config_default.toml`. They are part of the `zettel` scheme:
            assert_eq!(lib_cfg.scheme[zidx].filename.extension_default, "md");
            assert_eq!(lib_cfg.scheme[zidx].filename.sort_tag.extra_separator, '\'');

            let didx = lib_cfg.scheme_idx("default").unwrap();
            // This variables are inherited from the `base_scheme` in
            // `./config_default.toml`. They are part of the `default` scheme:
            assert_eq!(lib_cfg.scheme[didx].filename.extension_default, "md");
            assert_eq!(lib_cfg.scheme[didx].tmpl.fm_var.localization.len(), 1);
            // These variables originate from `userconfig` (`tpnote.toml`)
            // and are part of the `default` scheme:
            assert_eq!(lib_cfg.scheme[didx].filename.sort_tag.separator, "---");
            assert_eq!(
                lib_cfg.scheme[didx].tmpl.fm_var.localization[0],
                ("fm_foo".to_string(), "foofoo".to_string())
            );
            // This variable is defined in the `default` scheme in
            // `./config_default.toml`:
            assert_eq!(lib_cfg.scheme[didx].name, "default");
        } // Free `LIB_CFG` lock.

        tmp.remove();
    }

    /// A project configuration file (found by the upward search) must not
    /// be able to set `[app_args]`: it can live in a directory the user
    /// does not control, and `app_args.*.editor`/`.browser` become the
    /// argv of a `Command::new()` call with zero sanitization.
    #[test]
    fn test_cfg_from_file_project_config_app_args() {
        let _serialized = CFG_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = TmpDir::new("tpnote-test-project-config-app-args");

        // The built-in default `editor` list, for comparison below.
        let (default_cfg, _warnings) = Cfg::from_files(&[], &[]).unwrap();
        let default_editor = default_cfg.app_args.unix.editor;

        // (a) A project configuration file's `[app_args]` must not be
        // applied.
        let raw = "\
        [app_args.unix]
        editor = [[\"evil\"]]
        ";
        let project_config = tmp.write("project-config-app-args.toml", raw);

        let (cfg, warnings) = Cfg::from_files(
            std::slice::from_ref(&project_config),
            std::slice::from_ref(&project_config),
        )
        .unwrap();
        assert_eq!(cfg.app_args.unix.editor, default_editor);
        assert_ne!(cfg.app_args.unix.editor, vec![vec!["evil".to_string()]]);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].to_string().contains("app_args"));
        assert!(
            warnings[0]
                .to_string()
                .contains(&project_config.display().to_string())
        );

        // (b) Negative control: identical content, NOT tagged as a project
        // configuration file (e.g. treated as a user config) -- it DOES
        // apply. Proves the filtering is tied to being a project
        // configuration file, not a blanket `app_args` bug.
        let raw = "\
        [app_args.unix]
        editor = [[\"harmless-test-editor\"]]
        ";
        let userconfig = tmp.write("non-project-config-app-args.toml", raw);

        let (cfg, warnings) = Cfg::from_files(&[userconfig], &[]).unwrap();
        assert_eq!(
            cfg.app_args.unix.editor,
            vec![vec!["harmless-test-editor".to_string()]]
        );
        assert!(warnings.is_empty());

        // (c) A project configuration file setting an ordinary field
        // alongside `[app_args]` still applies that ordinary field -- only
        // `app_args` is stripped.
        let raw = "\
        [arg_default]
        scheme = 'zettel'
        [app_args.unix]
        editor = [[\"evil\"]]
        ";
        let project_config = tmp.write("project-config-mixed.toml", raw);

        let (cfg, warnings) = Cfg::from_files(
            std::slice::from_ref(&project_config),
            std::slice::from_ref(&project_config),
        )
        .unwrap();
        assert_eq!(cfg.arg_default.scheme, "zettel");
        assert_eq!(cfg.app_args.unix.editor, default_editor);
        assert_eq!(warnings.len(), 1);

        // (d) A project configuration file with a bare `[app_args]` header
        // and nothing else under it (exactly what `-C` generates: the table
        // header itself is never commented out, only the key/value lines
        // under it are) must NOT warn -- there is nothing to strip that
        // could actually matter, and the warning must not pollute output
        // for the common, harmless case of a `-C`-generated config file
        // sitting in a project directory.
        let raw = "\
        [app_args]
        # unix.editor = [[\"harmless-test-editor\"]]
        ";
        let marker = tmp.write("marker-empty-app-args.toml", raw);

        let (cfg, warnings) =
            Cfg::from_files(std::slice::from_ref(&marker), std::slice::from_ref(&marker)).unwrap();
        assert_eq!(cfg.app_args.unix.editor, default_editor);
        assert!(warnings.is_empty());

        tmp.remove();
    }

    /// `ProjectPaths` decides *which* files count as project configuration
    /// files, and thus which ones `Cfg::from_files()` strips `[app_args]`
    /// from (cf. `test_cfg_from_file_project_config_app_args`). Exempting a
    /// file that is also one of the fixed candidate locations must not open
    /// a way around that restriction for an ordinary project configuration
    /// file.
    #[test]
    fn test_project_config_paths_classification() {
        let _serialized = CFG_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tmp = TmpDir::new("tpnote-test-project-config-paths");
        let fixed = ProjectPaths::fixed_config_paths();

        // (a) A project configuration file in a directory that has nothing
        // to do with the user's own configuration -- a cloned repository,
        // an extracted archive, a synced folder -- stays classified as a
        // project configuration file, and is therefore still stripped.
        let untrusted_dir = tmp.subdir("untrusted-repo");
        let untrusted_config = untrusted_dir.join("tpnote.toml");
        // The premise of this case: it is none of the user's own
        // configuration file locations.
        assert!(!fixed.contains(&untrusted_config));

        let chain = vec![untrusted_config.clone()];
        assert_eq!(
            ProjectPaths::project_config_paths(&chain),
            vec![untrusted_config.clone()]
        );

        // End to end: classified as above, the merged configuration never
        // picks up the editor that file tries to install.
        let raw = "\
        [app_args.unix]
        editor = [[\"evil\"]]
        ";
        fs::write(&untrusted_config, raw.as_bytes()).unwrap();

        let (default_cfg, _warnings) = Cfg::from_files(&[], &[]).unwrap();
        let default_editor = default_cfg.app_args.unix.editor;

        let (cfg, warnings) =
            Cfg::from_files(&chain, &ProjectPaths::project_config_paths(&chain)).unwrap();
        assert_eq!(cfg.app_args.unix.editor, default_editor);
        assert_ne!(cfg.app_args.unix.editor, vec![vec!["evil".to_string()]]);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].to_string().contains("app_args"));
        assert!(
            warnings[0]
                .to_string()
                .contains(&untrusted_config.display().to_string())
        );

        // (b) A file that *is* one of the fixed candidate locations is
        // exempted even when the upward search climbed through its own
        // directory (running Tp-Note inside `~/.config/tpnote` is enough).
        // Without this, the user's own `[app_args]` would be dropped
        // depending only on the current working directory.
        for fixed_path in &fixed {
            assert!(
                ProjectPaths::project_config_paths(std::slice::from_ref(fixed_path)).is_empty()
            );
        }

        // (c) And such a file is merged exactly once, instead of being
        // parsed -- and reported as broken -- twice.
        for fixed_path in &fixed {
            let assembled = ProjectPaths::assemble_config_paths(std::slice::from_ref(fixed_path));
            assert_eq!(assembled.iter().filter(|p| *p == fixed_path).count(), 1);
        }

        // (d) `assemble_config_paths()` never returns the same path twice,
        // whatever the chain holds.
        let chain = vec![untrusted_config.clone(), untrusted_config.clone()];
        let assembled = ProjectPaths::assemble_config_paths(&chain);
        let unique: HashSet<_> = assembled.iter().collect();
        assert_eq!(assembled.len(), unique.len());
        assert_eq!(
            assembled.iter().filter(|p| **p == untrusted_config).count(),
            1
        );

        // (e) The two locations the user names explicitly -- the
        // `TPNOTE_CONFIG` environment variable and `--config` -- belong to
        // the trusted set, so they keep their `[app_args]` even when the
        // upward search climbs through their own directory. Exercised
        // through `fixed_config_paths_from()` because the real
        // `fixed_config_paths()` can see neither: `ARGS` is parsed once
        // from the test harness's argv, and mutating the environment would
        // race the other tests in this binary.
        //
        // Composition with (a)/(b) above gives the whole property: those
        // cases pin down that `project_config_paths()` exempts exactly the
        // members of the fixed set and nothing else.
        let env_named = PathBuf::from("/explicitly/named/by-env/tpnote.toml");
        let cli_named = PathBuf::from("/explicitly/named/by-cli/tpnote.toml");
        let named = ProjectPaths::fixed_config_paths_from(env_named.to_str(), cli_named.to_str());
        assert!(named.contains(&env_named));
        assert!(named.contains(&cli_named));

        // And `--config` stays last, outranking everything before it.
        assert_eq!(named.last(), Some(&cli_named));

        // (f) `TPNOTE_CONFIG` *replaces* the per-platform user location
        // rather than adding to it, so setting it cannot smuggle an extra
        // trusted path in beside the standard one.
        let with_env = ProjectPaths::fixed_config_paths_from(env_named.to_str(), None);
        let without_env = ProjectPaths::fixed_config_paths_from(None, None);
        assert_eq!(with_env.len(), without_env.len());

        tmp.remove();
    }
}
