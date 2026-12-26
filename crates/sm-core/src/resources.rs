use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::archive::extract_zip_safe;
use crate::error::CoreError;
use crate::settings::validate_id;

pub const RESOURCES_MANIFEST_NAME: &str = "resources.toml";
const RECEIPTS_DIR_NAME: &str = ".installed";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceManifest {
    #[serde(default)]
    pub resource: Vec<ResourceEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceEntry {
    pub id: String,
    pub category: String,
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub license: String,
    pub url: String,
    pub sha256: String,
    pub target_subdir: String,
    #[serde(default = "default_archive_mode")]
    pub archive: String,
    #[serde(default)]
    pub size_bytes: u64,
}

fn default_archive_mode() -> String {
    "none".to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct ResourceStatusDto {
    #[serde(flatten)]
    pub entry: ResourceEntry,
    pub installed: bool,
    pub local_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct InstallReceipt {
    id: String,
    version: String,
    sha256: String,
    files: Vec<String>,
}

fn validate_subdir(subdir: &str) -> Result<PathBuf, CoreError> {
    if subdir.is_empty() || subdir.contains('\0') {
        return Err(CoreError::InvalidPath("target_subdir darf nicht leer sein.".to_string()));
    }
    let normalized = subdir.replace('\\', "/");
    let p = Path::new(&normalized);
    if p.is_absolute() {
        return Err(CoreError::InvalidPath(format!(
            "Absoluter target_subdir nicht erlaubt: '{subdir}'"
        )));
    }
    let mut clean = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::Normal(part) => clean.push(part),
            _ => {
                return Err(CoreError::InvalidPath(format!(
                    "Unsicherer target_subdir nicht erlaubt: '{subdir}'"
                )));
            }
        }
    }
    Ok(clean)
}

fn receipt_path(data_dir: &Path, entry: &ResourceEntry) -> Result<PathBuf, CoreError> {
    validate_id(&entry.id)?;
    let subdir = validate_subdir(&entry.target_subdir)?;
    Ok(data_dir
        .join(subdir)
        .join(RECEIPTS_DIR_NAME)
        .join(format!("{}.toml", entry.id)))
}

/// Lädt das Ressourcen-Manifest `assets/resources.toml`.
pub fn load_resource_manifest(assets_dir: &Path) -> Result<Vec<ResourceEntry>, CoreError> {
    let path = assets_dir.join(RESOURCES_MANIFEST_NAME);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|source| CoreError::Io {
        path: path.clone(),
        source,
    })?;
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    let parsed: ResourceManifest = toml::from_str(clean).map_err(|source| CoreError::TomlParse {
        path,
        source,
    })?;
    Ok(parsed.resource)
}

/// Liefert alle Manifest-Einträge inkl. lokalem Installationsstatus.
pub fn list_resources_with_status(
    assets_dir: &Path,
    data_dir: &Path,
) -> Result<Vec<ResourceStatusDto>, CoreError> {
    let entries = load_resource_manifest(assets_dir)?;
    let mut out = Vec::with_capacity(entries.len());

    for entry in entries {
        let mut installed = false;
        let mut local_path = None;
        if let Ok(rp) = receipt_path(data_dir, &entry) {
            if rp.is_file() {
                if let Ok(raw) = fs::read_to_string(&rp) {
                    if let Ok(receipt) = toml::from_str::<InstallReceipt>(&raw) {
                        if let Ok(subdir) = validate_subdir(&entry.target_subdir) {
                            let target_root = data_dir.join(subdir);
                            let any_exists = receipt
                                .files
                                .iter()
                                .any(|f| target_root.join(f).exists());
                            if any_exists {
                                installed = true;
                                local_path = Some(target_root.to_string_lossy().into_owned());
                            }
                        }
                    }
                }
            }
        }
        out.push(ResourceStatusDto {
            entry,
            installed,
            local_path,
        });
    }

    Ok(out)
}

/// Berechnet SHA-256 einer Datei (streaming) und prüft strikt gegen `expected_hex`.
pub fn verify_sha256_file(path: &Path, expected_hex: &str) -> Result<String, CoreError> {
    let expected = expected_hex.trim().to_ascii_lowercase();
    if expected.len() != 64 || !expected.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(CoreError::InvalidPath(
            "Ungültiger erwarteter SHA-256-Hash im Manifest (64 Hex-Zeichen erforderlich)."
                .to_string(),
        ));
    }
    let mut file = File::open(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let read = file.read(&mut buf).map_err(|source| CoreError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    let digest = hasher.finalize();
    let actual = digest.iter().map(|b| format!("{b:02x}")).collect::<String>();
    if actual != expected {
        return Err(CoreError::InvalidPath(format!(
            "SHA-256-Prüfung fehlgeschlagen (erwartet {expected}, erhalten {actual})."
        )));
    }
    Ok(actual)
}

fn filename_from_url(url: &str, fallback_id: &str) -> String {
    let no_query = url.split('?').next().unwrap_or(url);
    let candidate = no_query.rsplit('/').next().unwrap_or("");
    let clean: String = candidate
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if clean.is_empty() {
        format!("{fallback_id}.bin")
    } else {
        clean
    }
}

/// Verifiziert eine heruntergeladene Datei per SHA-256, entpackt optional per `extract_zip_safe`
/// und installiert sie atomar in `<data_dir>/<target_subdir>/` inkl. Receipt.
pub fn install_verified_resource_from_file(
    entry: &ResourceEntry,
    tmp_file: &Path,
    data_dir: &Path,
) -> Result<PathBuf, CoreError> {
    validate_id(&entry.id)?;
    let subdir = validate_subdir(&entry.target_subdir)?;

    if let Err(err) = verify_sha256_file(tmp_file, &entry.sha256) {
        let _ = fs::remove_file(tmp_file);
        return Err(err);
    }

    let target_dir = data_dir.join(&subdir);
    fs::create_dir_all(&target_dir).map_err(|source| CoreError::Io {
        path: target_dir.clone(),
        source,
    })?;
    let canon_target = target_dir.canonicalize().map_err(|source| CoreError::Io {
        path: target_dir.clone(),
        source,
    })?;

    let mut installed_files = Vec::new();
    if entry.archive.eq_ignore_ascii_case("zip") {
        let staging = target_dir.join(format!(".staging-{}", entry.id));
        if staging.exists() {
            let _ = fs::remove_dir_all(&staging);
        }
        let extracted = extract_zip_safe(tmp_file, &staging)?;
        let canon_staging = staging.canonicalize().map_err(|source| CoreError::Io {
            path: staging.clone(),
            source,
        })?;
        for src in extracted {
            let rel = src
                .strip_prefix(&canon_staging)
                .map_err(|_| CoreError::InvalidPath(src.display().to_string()))?;
            let dst = canon_target.join(rel);
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
            if dst.exists() {
                let _ = fs::remove_file(&dst);
            }
            fs::rename(&src, &dst).map_err(|source| CoreError::Io {
                path: dst.clone(),
                source,
            })?;
            installed_files.push(rel.to_string_lossy().replace('\\', "/"));
        }
        let _ = fs::remove_dir_all(&staging);
        let _ = fs::remove_file(tmp_file);
    } else {
        let fname = filename_from_url(&entry.url, &entry.id);
        let dst = canon_target.join(&fname);
        if dst.exists() {
            let _ = fs::remove_file(&dst);
        }
        fs::rename(tmp_file, &dst).map_err(|source| CoreError::Io {
            path: dst.clone(),
            source,
        })?;
        installed_files.push(fname);
    }

    let rp = receipt_path(data_dir, entry)?;
    if let Some(parent) = rp.parent() {
        fs::create_dir_all(parent).map_err(|source| CoreError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let receipt = InstallReceipt {
        id: entry.id.clone(),
        version: entry.version.clone(),
        sha256: entry.sha256.to_ascii_lowercase(),
        files: installed_files,
    };
    let content = toml::to_string_pretty(&receipt)?;
    fs::write(&rp, content.as_bytes()).map_err(|source| CoreError::Io { path: rp, source })?;

    Ok(canon_target)
}

/// Entfernt eine installierte Ressource anhand ihres Receipts sicher aus `<data_dir>/`.
pub fn remove_resource(assets_dir: &Path, data_dir: &Path, id: &str) -> Result<(), CoreError> {
    validate_id(id)?;
    let entries = load_resource_manifest(assets_dir)?;
    let entry = entries
        .iter()
        .find(|e| e.id == id)
        .ok_or_else(|| CoreError::InvalidPath(format!("Unbekannte Ressource: '{id}'")))?;
    let rp = receipt_path(data_dir, entry)?;
    if !rp.is_file() {
        return Ok(());
    }
    let subdir = validate_subdir(&entry.target_subdir)?;
    let target_dir = data_dir.join(subdir);
    let canon_target = target_dir.canonicalize().map_err(|source| CoreError::Io {
        path: target_dir.clone(),
        source,
    })?;

    if let Ok(raw) = fs::read_to_string(&rp) {
        if let Ok(receipt) = toml::from_str::<InstallReceipt>(&raw) {
            for rel in receipt.files {
                let candidate = canon_target.join(&rel);
                if candidate.is_file() {
                    if let Ok(canon_file) = candidate.canonicalize() {
                        if canon_file.starts_with(&canon_target) {
                            let _ = fs::remove_file(canon_file);
                        }
                    }
                }
            }
        }
    }
    let _ = fs::remove_file(&rp);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::time::{SystemTime, UNIX_EPOCH};
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn tmp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("sm_res_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sha256_hex(data: &[u8]) -> String {
        let d = Sha256::digest(data);
        d.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn sha256_mismatch_deletes_temp_file() {
        let root = tmp_dir("mismatch");
        let tmp = root.join("download.bin");
        fs::write(&tmp, b"hello").unwrap();
        let entry = ResourceEntry {
            id: "test-res".to_string(),
            category: "csl".to_string(),
            name: "Test".to_string(),
            version: "1.0".to_string(),
            license: "MIT".to_string(),
            url: "https://example.com/test.csl".to_string(),
            sha256: "a".repeat(64),
            target_subdir: "csl".to_string(),
            archive: "none".to_string(),
            size_bytes: 5,
        };
        assert!(install_verified_resource_from_file(&entry, &tmp, &root.join("data")).is_err());
        assert!(!tmp.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn zip_resource_install_status_and_remove_roundtrip() {
        let root = tmp_dir("zip");
        let assets = root.join("assets");
        let data = root.join("data");
        fs::create_dir_all(&assets).unwrap();

        let tmp_zip = root.join("pkg.zip");
        {
            let f = File::create(&tmp_zip).unwrap();
            let mut w = ZipWriter::new(f);
            w.start_file("sample.txt", SimpleFileOptions::default()).unwrap();
            w.write_all(b"synonym-data").unwrap();
            w.finish().unwrap();
        }
        let zip_bytes = fs::read(&tmp_zip).unwrap();
        let hash = sha256_hex(&zip_bytes);

        let entry = ResourceEntry {
            id: "demo-dict".to_string(),
            category: "dictionary".to_string(),
            name: "Demo Dict".to_string(),
            version: "1.0".to_string(),
            license: "MIT".to_string(),
            url: "https://example.com/demo.zip".to_string(),
            sha256: hash,
            target_subdir: "dicts".to_string(),
            archive: "zip".to_string(),
            size_bytes: zip_bytes.len() as u64,
        };
        let manifest_toml = toml::to_string_pretty(&ResourceManifest {
            resource: vec![entry.clone()],
        })
        .unwrap();
        fs::write(assets.join(RESOURCES_MANIFEST_NAME), manifest_toml).unwrap();

        install_verified_resource_from_file(&entry, &tmp_zip, &data).unwrap();
        assert!(data.join("dicts").join("sample.txt").is_file());

        let list = list_resources_with_status(&assets, &data).unwrap();
        assert!(list[0].installed);

        remove_resource(&assets, &data, "demo-dict").unwrap();
        assert!(!data.join("dicts").join("sample.txt").exists());
        let list_after = list_resources_with_status(&assets, &data).unwrap();
        assert!(!list_after[0].installed);

        let _ = fs::remove_dir_all(&root);
    }
}
