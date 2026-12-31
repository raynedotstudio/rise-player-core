//! Newer versions of this core itself, which an app can download and load at its next start in place
//! of the one it came with.
//!
//! A release holds one package for each system, named `rise-core-<version>-abi<abi>-<system>.zip`.
//! Its manifest says the same as its name and is signed like an extension's, so nothing else that
//! was signed can be installed as the core.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::net::Request;
use super::{Client, Failure};
use crate::error::{CoreError, CoreResult};
use crate::extensions::package::{Package, Signer, MANIFEST};
use crate::files::version_numbers;

const RELEASES: &str = "https://api.github.com/repos/raynedotstudio/rise-player-core/releases";
/// The version of this core.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const ID: &str = "rise-core";
/// Several times the largest there is.
const MOST_BYTES: usize = 256 * 1024 * 1024;

/// A version of the core that this app can load.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CoreRelease {
    pub version: String,
    pub url: String,
}

#[derive(Deserialize)]
struct Release {
    draft: bool,
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

/// What this was built for, such as `win-arm64`.
fn system() -> String {
    let system = match std::env::consts::OS {
        "windows" => "win",
        "macos" => "osx",
        other => other,
    };
    let processor = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        other => other,
    };
    format!("{system}-{processor}")
}

/// The newest release after `current` with a package for this app; `None` when the answer cannot be
/// read, and `Some(None)` when there is none.
fn newest(releases: &[u8], current: &str, abi: u32, system: &str) -> Option<Option<CoreRelease>> {
    let releases: Vec<Release> = serde_json::from_slice(releases).ok()?;
    let ending = format!("-abi{abi}-{system}.zip");
    let assets = releases
        .into_iter()
        .filter(|release| !release.draft && !release.prerelease)
        .flat_map(|release| release.assets);
    let newest = assets
        .filter_map(|asset| {
            let version = asset.name.strip_prefix("rise-core-")?;
            let version = version.strip_suffix(&ending)?.to_owned();
            let numbers = version_numbers(&version)?;
            let url = asset.browser_download_url;
            Some((numbers, CoreRelease { version, url }))
        })
        .max_by_key(|(numbers, _)| *numbers)
        .filter(|(numbers, _)| version_numbers(current).is_some_and(|old| *numbers > old));
    Some(newest.map(|(_, release)| release))
}

/// Checks a package and puts it in a folder of its own, named after its version, in `folder`.
fn install(
    package: Vec<u8>,
    folder: &Path,
    abi: u32,
    system: &str,
    signer: &Signer,
) -> CoreResult<String> {
    let refused = |reason: &str| Err(CoreError::Refused(reason.into()));
    let mut package = Package::read(Cursor::new(package))?;
    let verified = package.verify(signer)?;
    let manifest: Value = serde_json::from_slice(&verified.manifest)
        .map_err(|error| CoreError::parse(MANIFEST, &error))?;
    let text = |name: &str| manifest.get(name).and_then(Value::as_str).unwrap_or("");
    if text("id") != ID {
        return refused("The package is not Rise's core.");
    }
    if manifest.get("abi").and_then(Value::as_u64) != Some(abi.into()) || text("system") != system {
        return refused("This version of the core does not work with this version of the app.");
    }
    let version = text("version");
    // It names a folder, too.
    match (version_numbers(version), version_numbers(VERSION)) {
        (Some(new), Some(old)) if new > old => {}
        _ => return refused("The package is not newer than the core in use."),
    }

    let (target, staging) = (
        folder.join(version),
        folder.join(format!("{version}.installing")),
    );
    let clear = |path: &Path| match fs::remove_dir_all(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(CoreError::io(path, error))
        }
        _ => Ok(()),
    };
    clear(&staging)?;
    let mut put_in_place = || {
        fs::create_dir_all(&staging).map_err(|e| CoreError::io(&staging, e))?;
        package.extract(&verified, &staging)?;
        clear(&target)?;
        fs::rename(&staging, &target).map_err(|e| CoreError::io(&target, e))
    };
    if let Err(error) = put_in_place() {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    Ok(version.to_owned())
}

impl Client {
    /// The newest version of the core that an app made for `abi` can load, when it is newer than
    /// this one.
    pub async fn newer_core(&self, abi: u32) -> Result<Option<CoreRelease>, Failure> {
        let request = Request::get(RELEASES)
            .header("User-Agent", "RiseMediaPlayer")
            .header("Accept", "application/vnd.github+json")
            .at_most(8 * 1024 * 1024);
        let releases = self.net.public(request).await;
        releases
            .and_then(|releases| newest(&releases, VERSION, abi, &system()))
            .ok_or_else(|| Failure::Unreadable("The releases of the core cannot be read.".into()))
    }

    /// Downloads a version of the core into `folder`, and gives the version.
    pub async fn install_core(
        &self,
        url: &str,
        folder: &Path,
        abi: u32,
    ) -> Result<String, Failure> {
        let request = Request::get(url).at_most(MOST_BYTES);
        let Some(package) = self.net.public(request).await else {
            return Err(Failure::Unreadable(
                "The core could not be downloaded.".into(),
            ));
        };
        Ok(install(
            package,
            folder,
            abi,
            &system(),
            &Signer::release()?,
        )?)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sha2::{Digest, Sha256};

    use super::*;
    use crate::extensions::archive::tests::zip;
    use crate::extensions::package::hex;
    use crate::extensions::package::tests::{sign, signer, Folder};

    const DLL: &[u8] = b"MZ a core";

    fn package(id: &str, version: &str, abi: u32, system: &str) -> Vec<u8> {
        let files = json!({ "rise_core.dll": hex(Sha256::digest(DLL)) });
        let manifest = json!({
            "id": id, "version": version, "abi": abi, "system": system,
            "entry": "rise_core.dll", "files": files,
        });
        let manifest = manifest.to_string().into_bytes();
        let signature = sign(&manifest);
        zip(&[
            ("manifest.json", &manifest),
            ("signature.sig", &signature),
            ("rise_core.dll", DLL),
        ])
    }

    #[test]
    fn the_newest_release_that_fits_is_offered() {
        let asset = |name: &str| json!({ "name": name, "browser_download_url": name });
        let release = |draft: bool, preview: bool, names: &[&str]| {
            let assets: Vec<_> = names.iter().map(|name| asset(name)).collect();
            json!({ "draft": draft, "prerelease": preview, "assets": assets })
        };
        let releases = json!([
            release(true, false, &["rise-core-9.0.0-abi5-win-x64.zip"]),
            release(false, true, &["rise-core-8.0.0-abi5-win-x64.zip"]),
            release(false, false, &["rise-core-0.12.0-abi6-win-x64.zip"]),
            release(false, false, &["rise-core-0.9.0-abi5-win-x64.zip"]),
            release(
                false,
                false,
                &[
                    "rise-core-0.10.0-abi5-win-arm64.zip",
                    "rise-core-0.10.0-abi5-win-x64.zip",
                    "notes.txt"
                ]
            ),
        ])
        .to_string();
        let newest = |current: &str| {
            let found = newest(releases.as_bytes(), current, 5, "win-x64");
            found.expect("readable").map(|release| release.url)
        };
        let expected = "rise-core-0.10.0-abi5-win-x64.zip";
        assert_eq!(newest("0.9.0").as_deref(), Some(expected));
        assert_eq!(newest("0.10.0"), None);
        assert_eq!(newest("1.0.0"), None);
        assert_eq!(super::newest(b"{}", "0.1.0", 5, "win-x64"), None);
        assert_eq!(super::newest(b"[]", "0.1.0", 5, "win-x64"), Some(None));
    }

    #[test]
    fn a_core_is_installed_only_when_it_is_one_for_this_app() {
        let folder = Folder::new("core");
        let signer = signer();
        let install = |package| install(package, &folder.0, 5, "win-x64", &signer);
        for wrong in [
            package("sample", "99.0.0", 5, "win-x64"),
            package(ID, "99.0.0", 6, "win-x64"),
            package(ID, "99.0.0", 5, "win-arm64"),
            package(ID, VERSION, 5, "win-x64"),
            package(ID, "../99.0", 5, "win-x64"),
            b"not a package".to_vec(),
        ] {
            assert!(matches!(install(wrong), Err(CoreError::Refused(_))));
        }
        assert!(!folder.0.exists(), "nothing is written of a wrong one");

        // The second time takes the place of the first.
        for _ in 0..2 {
            let version = install(package(ID, "99.0.0", 5, "win-x64")).expect("installed");
            assert_eq!(version, "99.0.0");
        }
        let file = folder.0.join("99.0.0").join("rise_core.dll");
        assert_eq!(fs::read(file).expect("the file"), DLL);
        assert_eq!(fs::read_dir(&folder.0).expect("the folder").count(), 1);
    }
}
