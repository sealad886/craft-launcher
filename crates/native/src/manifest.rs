//! The launcher's record of what it installed itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use artcraft_launcher_core::PackageKind;
use serde::{Deserialize, Serialize};

/// One app the launcher installed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub version: String,
    pub kind: PackageKind,
    /// The `.app`, the exe, the AppImage, or the folder of an unpacked tarball.
    pub path: PathBuf,
    /// Unix seconds.
    pub installed_at: i64,
    /// Every file installed, for tree installs (FreeBSD), so removal takes exactly those.
    #[serde(default)]
    pub files: Vec<PathBuf>,
    /// The files are in a system prefix and removing them needs root.
    #[serde(default)]
    pub needs_root: bool,
}

/// The release behind a Windows Installer copy the launcher installed. Windows Installer keeps
/// only the numbers of a version, so `0.24.0-rc.1` reads back as `0.24.0`; this keeps the release
/// the launcher checked and installed, tied to the one registration (`package`, its product code)
/// that install made. Every package build gets a new product code, so a copy installed any other
/// way never matches it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledRelease {
    pub tag: String,
    /// The full version, pre-release label included.
    pub version: String,
    pub package: String,
}

/// One command-line tool the launcher installed beside an app (macOS).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliRecord {
    pub version: String,
    /// The folder the tool was installed into, under the launcher's own `cli` folder.
    pub folder: PathBuf,
    /// The link to the tool in the launcher's `cli/bin` folder, the one place a PATH line needs.
    pub link: PathBuf,
    /// Unix seconds.
    pub installed_at: i64,
    /// Identifies the directory placed at `folder`, even if another directory later takes its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder_identity: Option<CliFolderIdentity>,
    /// The executable whose version was checked before placement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable: Option<ExecutableIdentity>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliFolderIdentity {
    device: u64,
    inode: u64,
    created: std::time::SystemTime,
}

#[cfg(unix)]
impl CliFolderIdentity {
    pub(crate) fn from_metadata(metadata: &std::fs::Metadata) -> std::io::Result<Self> {
        use std::os::unix::fs::MetadataExt;
        Ok(Self { device: metadata.dev(), inode: metadata.ino(), created: metadata.created()? })
    }
}

/// A replacement or an in-place update invalidates a previously verified version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutableIdentity {
    device: u64,
    inode: u64,
    changed: (i64, i64),
}

#[cfg(unix)]
impl ExecutableIdentity {
    pub(crate) fn from_file(file: &std::fs::Metadata) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;
        file.is_file().then(|| Self { device: file.dev(), inode: file.ino(), changed: (file.ctime(), file.ctime_nsec()) })
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn read(bundle: &Path, plist: &plist::Dictionary) -> Option<Self> {
        let name = plist.get("CFBundleExecutable")?.as_string()?;
        if Path::new(name).file_name()?.to_str()? != name {
            return None;
        }
        Self::from_file(&std::fs::symlink_metadata(bundle.join("Contents/MacOS").join(name)).ok()?)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub apps: BTreeMap<String, Record>,
    #[cfg(target_os = "macos")]
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mac_prereleases: BTreeMap<String, ExecutableIdentity>,
    /// For copies the system's installer keeps the record of (`apps` has none for them).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub releases: BTreeMap<String, InstalledRelease>,
    /// Command-line tools, by app id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cli: BTreeMap<String, CliRecord>,
    /// Only the exact tool left behind by a failed app uninstall can be retried automatically.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cli_pending: BTreeMap<String, CliRecord>,
}

impl Manifest {
    pub(crate) fn record_app(&mut self, id: &str, record: Record) {
        #[cfg(target_os = "macos")]
        {
            self.mac_prereleases.remove(id);
            if record.kind == PackageKind::Dmg
                && artcraft_launcher_core::version::parse(&record.version).is_some_and(|v| !v.pre.is_empty())
                && let Ok(plist) = plist::Value::from_file(record.path.join("Contents/Info.plist"))
                && let Some(executable) = plist.as_dictionary().and_then(|dict| ExecutableIdentity::read(&record.path, dict))
            {
                self.mac_prereleases.insert(id.into(), executable);
            }
        }
        self.apps.insert(id.into(), record);
    }

    pub fn load(path: &Path) -> Self {
        std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        crate::paths::write_atomic(path, &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_survives_garbage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("installed.json");
        assert_eq!(Manifest::load(&path), Manifest::default());
        let mut m = Manifest::default();
        m.apps.insert(
            "photocraft".into(),
            Record { version: "0.5.0".into(), kind: PackageKind::AppImage, path: "/x/y".into(), installed_at: 1, files: vec![], needs_root: false },
        );
        m.releases.insert(
            "photocraft".into(),
            InstalledRelease { tag: "v0.6.0-rc.1".into(), version: "0.6.0-rc.1".into(), package: "{00000000-0000-0000-0000-000000000001}".into() },
        );
        m.save(&path).unwrap();
        assert_eq!(Manifest::load(&path), m);
        // A record written before `releases` existed still reads.
        std::fs::write(&path, br#"{"apps":{}}"#).unwrap();
        assert_eq!(Manifest::load(&path), Manifest::default());
        std::fs::write(&path, b"{not json").unwrap();
        assert_eq!(Manifest::load(&path), Manifest::default());
    }
}
