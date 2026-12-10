//! [`data_dir`]: the per-user data directory of an application (DECISIONS #7).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::{PlatformError, PlatformResult};

/// The OS conventions for the per-user data directory.
///
/// ```
/// use pragma_platform_core::DataDirConvention;
///
/// # #[cfg(target_os = "linux")]
/// assert_eq!(DataDirConvention::current(), DataDirConvention::Xdg);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DataDirConvention {
    /// `%APPDATA%` (the roaming application data folder).
    Windows,
    /// `$XDG_DATA_HOME`, or `$HOME/.local/share` when it is unset or not absolute.
    Xdg,
}

impl DataDirConvention {
    /// The convention of the OS the crate is compiled for.
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Xdg
        }
    }

    /// The base directory under this convention, reading environment variables through `var`.
    ///
    /// # Errors
    ///
    /// [`PlatformError::DataDirUnknown`] when the variables are missing or not absolute.
    ///
    /// ```
    /// use std::path::PathBuf;
    /// use pragma_platform_core::DataDirConvention;
    ///
    /// // A relative value is ignored, so `$HOME` must be absolute on the host (a drive on Windows).
    /// let home = if cfg!(windows) { r"C:\Users\ada" } else { "/home/ada" };
    /// let base = DataDirConvention::Xdg.base_dir(|name| match name {
    ///     "HOME" => Some(home.into()),
    ///     _ => None,
    /// })?;
    /// assert_eq!(base, PathBuf::from(home).join(".local").join("share"));
    /// # Ok::<(), pragma_platform_core::PlatformError>(())
    /// ```
    pub fn base_dir(self, var: impl Fn(&str) -> Option<OsString>) -> PlatformResult<PathBuf> {
        let absolute = |name: &str| {
            var(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        match self {
            Self::Windows => absolute("APPDATA").ok_or(PlatformError::DataDirUnknown {
                reason: "%APPDATA% is not set to an absolute path",
            }),
            Self::Xdg => absolute("XDG_DATA_HOME")
                .or_else(|| absolute("HOME").map(|home| home.join(".local").join("share")))
                .ok_or(PlatformError::DataDirUnknown {
                    reason: "neither $XDG_DATA_HOME nor $HOME is set to an absolute path",
                }),
        }
    }
}

/// Checks that `app_id` can name a directory on every supported OS: not empty, at most 255
/// bytes, one plain path component (no separators, no `.` or `..`, no characters Windows
/// forbids, no control characters, no trailing dot or space).
///
/// # Errors
///
/// [`PlatformError::InvalidAppId`] with the reason.
///
/// ```
/// use pragma_platform_core::validate_app_id;
///
/// assert!(validate_app_id("pragma-editor").is_ok());
/// assert!(validate_app_id("../etc").is_err());
/// assert!(validate_app_id("").is_err());
/// ```
pub fn validate_app_id(app_id: &str) -> PlatformResult<()> {
    let reject = |reason| {
        Err(PlatformError::InvalidAppId {
            app_id: app_id.to_owned(),
            reason,
        })
    };
    if app_id.is_empty() {
        return reject("it is empty");
    }
    if app_id.len() > 255 {
        return reject("it is longer than 255 bytes");
    }
    if app_id == "." || app_id == ".." {
        return reject("it is `.` or `..`");
    }
    if app_id.chars().any(|c| {
        c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
    }) {
        return reject("it contains a path separator, a reserved or a control character");
    }
    if app_id.ends_with('.') || app_id.ends_with(' ') || app_id.starts_with(' ') {
        return reject("it starts with a space or ends with a dot or a space");
    }
    Ok(())
}

/// The data directory of `app_id` under `base`, without touching the file system.
///
/// # Errors
///
/// [`PlatformError::InvalidAppId`] (see [`validate_app_id`]).
///
/// ```
/// use std::path::Path;
/// use pragma_platform_core::data_dir_in;
///
/// let dir = data_dir_in(Path::new("/home/ada/.local/share"), "pragma-editor")?;
/// assert!(dir.ends_with("pragma-editor"));
/// # Ok::<(), pragma_platform_core::PlatformError>(())
/// ```
pub fn data_dir_in(base: &Path, app_id: &str) -> PlatformResult<PathBuf> {
    validate_app_id(app_id)?;
    Ok(base.join(app_id))
}

/// The per-user data directory of `app_id`, created if missing: `%APPDATA%\<app_id>` on
/// Windows, `$XDG_DATA_HOME/<app_id>` (or `$HOME/.local/share/<app_id>`) on Linux. The engine
/// keeps settings and its crash sentinel there.
///
/// # Errors
///
/// [`PlatformError::InvalidAppId`], [`PlatformError::DataDirUnknown`] when the environment does
/// not name the base directory, [`PlatformError::DataDirIo`] when it cannot be created.
///
/// ```no_run
/// let dir = pragma_platform_core::data_dir("pragma-editor")?;
/// std::fs::write(dir.join("settings.ron"), "()").ok();
/// # Ok::<(), pragma_platform_core::PlatformError>(())
/// ```
pub fn data_dir(app_id: &str) -> PlatformResult<PathBuf> {
    let base = DataDirConvention::current().base_dir(|name| std::env::var_os(name))?;
    create_data_dir(&base, app_id)
}

/// [`data_dir`] under an explicit `base` (tests, portable installs): validates `app_id`,
/// creates `base/app_id` with its parents and returns it.
///
/// # Errors
///
/// [`PlatformError::InvalidAppId`], [`PlatformError::DataDirIo`].
///
/// ```
/// let base = std::env::temp_dir().join("pragma_platform_doc_data_dir");
/// let dir = pragma_platform_core::create_data_dir(&base, "game")?;
/// assert!(dir.is_dir());
/// # std::fs::remove_dir_all(&base).ok();
/// # Ok::<(), pragma_platform_core::PlatformError>(())
/// ```
pub fn create_data_dir(base: &Path, app_id: &str) -> PlatformResult<PathBuf> {
    let dir = data_dir_in(base, app_id)?;
    std::fs::create_dir_all(&dir).map_err(|source| PlatformError::DataDirIo {
        path: dir.clone(),
        source,
    })?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An absolute path on the host: `is_absolute` follows the host's rules, so the XDG tests
    /// need a drive on Windows.
    const DATA: &str = if cfg!(windows) { r"C:\data" } else { "/data" };
    const HOME: &str = if cfg!(windows) {
        r"C:\home\a"
    } else {
        "/home/a"
    };

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        }
    }

    #[test]
    fn xdg_prefers_data_home() {
        let base = DataDirConvention::Xdg
            .base_dir(env(&[("XDG_DATA_HOME", DATA), ("HOME", HOME)]))
            .unwrap();
        assert_eq!(base, PathBuf::from(DATA));
    }

    #[test]
    fn xdg_ignores_relative_data_home() {
        let base = DataDirConvention::Xdg
            .base_dir(env(&[("XDG_DATA_HOME", "rel"), ("HOME", HOME)]))
            .unwrap();
        assert_eq!(base, PathBuf::from(HOME).join(".local").join("share"));
        let err = DataDirConvention::Xdg
            .base_dir(env(&[("HOME", "")]))
            .unwrap_err();
        assert_eq!(err.code(), "platform.data_dir_unknown");
    }

    #[test]
    #[cfg(windows)]
    fn windows_uses_appdata() {
        let base = DataDirConvention::Windows
            .base_dir(env(&[("APPDATA", r"C:\Users\a\AppData\Roaming")]))
            .unwrap();
        assert_eq!(base, PathBuf::from(r"C:\Users\a\AppData\Roaming"));
    }

    #[test]
    fn windows_requires_appdata() {
        assert!(DataDirConvention::Windows.base_dir(env(&[])).is_err());
    }

    #[test]
    fn app_ids() {
        for good in ["pragma", "pragma.editor", "My Game 2", "игра"] {
            assert!(validate_app_id(good).is_ok(), "{good}");
        }
        let long = "a".repeat(256);
        for bad in [
            "", ".", "..", "a/b", "a\\b", "c:", "a\0", "a.", "a ", " a", "x?", &long,
        ] {
            assert!(
                matches!(
                    validate_app_id(bad),
                    Err(PlatformError::InvalidAppId { .. })
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn creates_the_directory() {
        let base =
            std::env::temp_dir().join(format!("pragma_platform_core_{}", std::process::id()));
        let dir = create_data_dir(&base, "app").unwrap();
        assert!(dir.is_dir());
        // Creating it again is fine.
        assert_eq!(create_data_dir(&base, "app").unwrap(), dir);
        // A file in the way is an I/O error, not a panic.
        let file = base.join("file");
        std::fs::write(&file, b"x").unwrap();
        let err = create_data_dir(&file, "app").unwrap_err();
        assert_eq!(err.code(), "platform.data_dir_io");
        std::fs::remove_dir_all(&base).unwrap();
    }
}
