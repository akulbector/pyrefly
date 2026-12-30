/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

//! Resolves a `ConfigFile` for project roots that have no `pyrefly.toml`
//! / `[tool.pyrefly]` section. Auto-detects nearby mypy/pyright configs
//! and migrates them in memory, or falls back to the basic preset with
//! Pyrefly's default type inference.

use std::path::Path;

use enum_iterator::all;
use tracing::debug;

use crate::base::ConfigBase;
use crate::base::Preset;
use crate::config::ConfigFile;
use crate::config::SynthesizedPresetReason;
use crate::error::ErrorDisplayConfig;
use crate::error_kind::ErrorKind;
use crate::migration::run::find_and_migrate_in_memory;

/// User-facing override for the unconfigured-config resolver. Maps to the
/// values of the `python.pyrefly.typeCheckingMode` VS Code setting plus
/// the implicit `Auto` (which means "let the resolver auto-detect").
///
/// Anything other than `Auto` skips auto-detection entirely and produces
/// an empty config with the corresponding preset.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum UnconfiguredOverride {
    /// Auto-detect from nearby mypy/pyright config; otherwise fall back to
    /// the basic preset's error severities with default type inference.
    #[default]
    Auto,
    /// Force `Off`.
    Off,
    /// Force `Basic`.
    Basic,
    /// Force `Legacy`.
    Legacy,
    /// Force `Default`.
    Default,
    /// Force `Strict`.
    Strict,
    /// Force All.
    All,
}

impl UnconfiguredOverride {
    /// Returns the preset this override forces, or `None` for `Auto`.
    fn explicit_preset(self) -> Option<Preset> {
        match self {
            Self::Auto => None,
            Self::Off => Some(Preset::Off),
            Self::Basic => Some(Preset::Basic),
            Self::Legacy => Some(Preset::Legacy),
            Self::Default => Some(Preset::Default),
            Self::Strict => Some(Preset::Strict),
            Self::All => Some(Preset::All),
        }
    }
}

impl From<Option<Preset>> for UnconfiguredOverride {
    fn from(preset: Option<Preset>) -> Self {
        match preset {
            None => Self::Auto,
            Some(Preset::Off) => Self::Off,
            Some(Preset::Basic) => Self::Basic,
            Some(Preset::Legacy) => Self::Legacy,
            Some(Preset::Default) => Self::Default,
            Some(Preset::Strict) => Self::Strict,
            Some(Preset::All) => Self::All,
        }
    }
}

/// Build a `ConfigFile` for a project root that has no `pyrefly.toml` /
/// `[tool.pyrefly]`.
///
/// - Any `over` value other than `Auto` produces an empty `ConfigFile`
///   with that preset and `synthesized_preset_reason = UserOverride`. The
///   user has explicitly chosen a behavior; we don't auto-detect.
/// - `Auto` searches for a nearby mypy/pyright config and runs the
///   in-memory migration. The migrated result already carries the right
///   preset (`Legacy` for mypy, `None`/Default for pyright); we just
///   stamp the matching `synthesized_preset_reason` on it.
/// - If nothing is found, falls back to `Preset::Basic` /
///   `NoNearbyConfig`, with the inference settings of `Preset::Default`.
/// - If migration fails (malformed config), logs at debug and falls back
///   to `Basic` / `NoNearbyConfig`. A broken nearby mypy.ini must not
///   prevent Pyrefly from running.
pub fn resolve_unconfigured_config(start: &Path, over: UnconfiguredOverride) -> ConfigFile {
    if let Some(preset) = over.explicit_preset() {
        return ConfigFile {
            root: ConfigBase {
                preset: Some(preset),
                ..Default::default()
            },
            project_includes: ConfigFile::default_project_includes(),
            synthesized_preset_reason: Some(SynthesizedPresetReason::UserOverride),
            ..Default::default()
        };
    }

    match find_and_migrate_in_memory(start) {
        Ok(Some((mut cfg, kind))) => {
            // Migrated mypy configs that didn't set `files` come back
            // with empty `project_includes`; substitute pyrefly's
            // defaults so the project's source files are still
            // discovered.
            if cfg.project_includes.is_empty() {
                cfg.project_includes = ConfigFile::default_project_includes();
            }
            cfg.synthesized_preset_reason = Some(SynthesizedPresetReason::Migrated(kind));
            cfg
        }
        Ok(None) => basic_fallback(),
        Err(e) => {
            debug!(
                "Failed to migrate nearby mypy/pyright config; falling back to Basic preset: {e:#}",
            );
            basic_fallback()
        }
    }
}

/// The basic preset's error severities with the default preset's type
/// inference. The inference settings are set explicitly so that they take
/// precedence over the values that `Preset::Basic` would otherwise apply.
///
/// Each error kind takes the less severe of its basic and default
/// severities. The fallback checks unannotated code as the default preset
/// does, so turning on that checking never makes a kind more severe than
/// the default preset makes it.
fn basic_fallback() -> ConfigFile {
    let defaults = ConfigBase::builtin_defaults();
    let basic = Preset::Basic
        .apply()
        .errors
        .expect("the basic preset sets a severity for every error kind");
    let errors = all::<ErrorKind>()
        .map(|kind| (kind, basic.severity(kind).min(kind.default_severity())))
        .collect();
    ConfigFile {
        root: ConfigBase {
            preset: Some(Preset::Basic),
            errors: Some(ErrorDisplayConfig::new(errors)),
            check_unannotated_defs: defaults.check_unannotated_defs,
            infer_return_types: defaults.infer_return_types,
            infer_with_first_use: defaults.infer_with_first_use,
            class_decorator_behavior: defaults.class_decorator_behavior,
            ..Default::default()
        },
        project_includes: ConfigFile::default_project_includes(),
        synthesized_preset_reason: Some(SynthesizedPresetReason::NoNearbyConfig),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use pyrefly_python::module_path::ModulePath;
    use pyrefly_util::fs_anyhow;

    use super::*;
    use crate::base::InferReturnTypes;
    use crate::error_kind::Severity;
    use crate::migration::run::MigratedConfigSource;
    use crate::migration::run::MigratedFromKind;

    #[test]
    fn test_explicit_override_skips_detection() -> anyhow::Result<()> {
        // Even though a mypy.ini is present, an explicit `Strict` override
        // wins and yields an empty config with that preset and the
        // `UserOverride` reason.
        let tmp = tempfile::tempdir()?;
        fs_anyhow::write(
            &tmp.path().join("mypy.ini"),
            b"[mypy]\ncheck_untyped_defs = True\n",
        )?;

        let cfg = resolve_unconfigured_config(tmp.path(), UnconfiguredOverride::Strict);
        assert_eq!(cfg.root.preset, Some(Preset::Strict));
        assert_eq!(
            cfg.synthesized_preset_reason,
            Some(SynthesizedPresetReason::UserOverride)
        );
        // Explicit overrides skip migration — no mypy values present.
        assert_eq!(cfg.root.check_unannotated_defs, None);
        // Pin the default-globs backfill on the IDE-override path too:
        // Pyrefly must still discover project files when the user picks
        // a preset directly.
        assert!(!cfg.project_includes.is_empty());
        Ok(())
    }

    #[test]
    fn test_off_override() {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = resolve_unconfigured_config(tmp.path(), UnconfiguredOverride::Off);
        assert_eq!(cfg.root.preset, Some(Preset::Off));
        assert_eq!(
            cfg.synthesized_preset_reason,
            Some(SynthesizedPresetReason::UserOverride)
        );
        assert!(!cfg.project_includes.is_empty());
    }

    #[test]
    fn test_auto_no_nearby_config_falls_back_to_basic() {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = resolve_unconfigured_config(tmp.path(), UnconfiguredOverride::Auto);
        assert_eq!(cfg.root.preset, Some(Preset::Basic));
        assert_eq!(
            cfg.synthesized_preset_reason,
            Some(SynthesizedPresetReason::NoNearbyConfig)
        );
        // The fallback keeps the default preset's inference.
        assert_eq!(cfg.root.check_unannotated_defs, Some(true));
        assert_eq!(cfg.root.infer_return_types, Some(InferReturnTypes::Checked));
        assert_eq!(cfg.root.infer_with_first_use, Some(true));
        // Pin the default-globs backfill: Pyrefly must still discover
        // project files even when no nearby config supplies them.
        assert!(!cfg.project_includes.is_empty());
    }

    /// The fallback checks unannotated code as the default preset does, so no error kind may be
    /// more severe than it is in either the basic or the default preset.
    #[test]
    fn test_fallback_severity_is_at_most_basic_and_default() {
        let tmp = tempfile::tempdir().unwrap();
        let path = ModulePath::filesystem(tmp.path().join("a.py"));
        let errors = |mut cfg: ConfigFile| {
            cfg.configure();
            cfg.errors(&path)
        };
        let fallback = errors(resolve_unconfigured_config(
            tmp.path(),
            UnconfiguredOverride::Auto,
        ));
        let basic = errors(resolve_unconfigured_config(
            tmp.path(),
            UnconfiguredOverride::Basic,
        ));
        let default = errors(resolve_unconfigured_config(
            tmp.path(),
            UnconfiguredOverride::Default,
        ));
        for kind in all::<ErrorKind>() {
            assert_eq!(
                fallback.severity(kind),
                basic.severity(kind).min(default.severity(kind)),
                "{kind:?}"
            );
        }
        assert_eq!(fallback.severity(ErrorKind::DivisionByZero), Severity::Warn);
    }

    /// Auto + mypy.ini → resolved config is a *full migration*: not just a
    /// preset choice, but also the migrated mypy options. Pinning the
    /// migrated value catches regressions where someone accidentally drops
    /// the migration and only sets the preset.
    #[test]
    fn test_auto_with_mypy_does_full_migration() -> anyhow::Result<()> {
        let tmp = tempfile::tempdir()?;
        fs_anyhow::write(
            &tmp.path().join("mypy.ini"),
            b"[mypy]\ncheck_untyped_defs = True\n",
        )?;

        let cfg = resolve_unconfigured_config(tmp.path(), UnconfiguredOverride::Auto);
        assert_eq!(cfg.root.preset, Some(Preset::Legacy));
        assert_eq!(
            cfg.synthesized_preset_reason,
            Some(SynthesizedPresetReason::Migrated(MigratedFromKind::Mypy(
                MigratedConfigSource::DedicatedFile
            )))
        );
        // Full migration: mypy's `check_untyped_defs = True` flows through
        // to pyrefly's `check_unannotated_defs = Some(true)`.
        assert_eq!(cfg.root.check_unannotated_defs, Some(true));
        // mypy.ini didn't set `files`, so the migrated config has no
        // includes — the backfill must kick in so Pyrefly still
        // discovers project files.
        assert!(!cfg.project_includes.is_empty());
        Ok(())
    }

    /// The in-memory migration path (used when running pyrefly with no
    /// `pyrefly.toml`) must expand `$MYPY_CONFIG_FILE_DIR` too — not only the
    /// on-disk `pyrefly init` path. The variable denotes the config's
    /// directory, which is the same base the caller
    /// (`apply_unconfigured_resolver_if_applicable`) later resolves relative
    /// paths against, so it migrates to a relative path that absolutizes back
    /// to the original location.
    #[test]
    fn test_auto_expands_config_file_dir_in_memory() -> anyhow::Result<()> {
        use std::path::PathBuf;

        let tmp = tempfile::tempdir()?;
        fs_anyhow::write(
            &tmp.path().join("mypy.ini"),
            b"[mypy]\nmypy_path = $MYPY_CONFIG_FILE_DIR/src\n",
        )?;

        let mut cfg = resolve_unconfigured_config(tmp.path(), UnconfiguredOverride::Auto);
        // In-memory migration expanded the variable to a portable relative path.
        assert_eq!(cfg.search_path_from_file, vec![PathBuf::from("src")]);

        // Mirroring `apply_unconfigured_resolver_if_applicable`, the caller then
        // resolves relative paths against the same root, recovering the real
        // `$MYPY_CONFIG_FILE_DIR/src` location.
        cfg.rewrite_with_path_to_config(tmp.path());
        assert_eq!(cfg.search_path_from_file, vec![tmp.path().join("src")]);
        Ok(())
    }

    #[test]
    fn test_auto_with_pyright_does_full_migration() -> anyhow::Result<()> {
        let tmp = tempfile::tempdir()?;
        fs_anyhow::write(
            &tmp.path().join("pyrightconfig.json"),
            br#"{ "include": ["src/**/*.py"], "reportMissingImports": "warning" }"#,
        )?;

        let cfg = resolve_unconfigured_config(tmp.path(), UnconfiguredOverride::Auto);
        // Pyright migration leaves preset as None (== Default behavior).
        assert_eq!(cfg.root.preset, None);
        assert_eq!(
            cfg.synthesized_preset_reason,
            Some(SynthesizedPresetReason::Migrated(
                MigratedFromKind::Pyright(MigratedConfigSource::DedicatedFile)
            ))
        );
        // Pin a migrated value so a regression in pyright's `include`
        // migration would actually fail. `assert!(!is_empty())` alone
        // would still pass because the default-globs backfill fires
        // whether or not migration ran.
        assert!(
            cfg.project_includes
                .globs()
                .iter()
                .any(|g| g.as_str().contains("src/**/*.py")),
            "pyright `include` should have migrated to project_includes; got: {:?}",
            cfg.project_includes,
        );
        Ok(())
    }

    /// Malformed nearby mypy.ini must not break the entire config load —
    /// we log debug and fall back to Basic.
    #[test]
    fn test_auto_with_malformed_mypy_falls_back_to_basic() -> anyhow::Result<()> {
        let tmp = tempfile::tempdir()?;
        fs_anyhow::write(
            &tmp.path().join("mypy.ini"),
            b"this is not valid ini\nno equals signs\n[unclosed",
        )?;

        let cfg = resolve_unconfigured_config(tmp.path(), UnconfiguredOverride::Auto);
        assert_eq!(cfg.root.preset, Some(Preset::Basic));
        assert_eq!(
            cfg.synthesized_preset_reason,
            Some(SynthesizedPresetReason::NoNearbyConfig)
        );
        // Pin the backfill on the malformed-config fallback path too.
        assert!(!cfg.project_includes.is_empty());
        Ok(())
    }
}
