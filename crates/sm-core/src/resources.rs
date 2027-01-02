use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::archive::extract_zip_safe;
use crate::error::CoreError;

pub const RESOURCES_MANIFEST_NAME: &str = "resources.toml";
const RECEIPTS_DIR_NAME: &str = ".installed";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceManifest {
    #[serde(default)]
    pub resource: Vec<ResourceEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceFileSpec {
    pub filename: String,
    pub url: String,
    pub sha256: String,
    #[serde(default)]
    pub size_bytes: u64,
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
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub sha256: String,
    pub target_subdir: String,
    #[serde(default = "default_archive_mode")]
    pub archive: String,
    #[serde(default)]
    pub size_bytes: u64,
    #[serde(default)]
    pub rolling: bool,
    #[serde(default)]
    pub files: Vec<ResourceFileSpec>,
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
    pub recommended: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendation_reason: Option<String>,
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

fn validate_safe_filename(name: &str) -> Result<String, CoreError> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.contains('\0')
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed == "."
        || trimmed == ".."
    {
        return Err(CoreError::InvalidPath(format!(
            "Unsicherer Dateiname im Ressourcen-Manifest: '{name}'"
        )));
    }
    let mut comps = Path::new(trimmed).components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) => Ok(trimmed.to_string()),
        _ => Err(CoreError::InvalidPath(format!(
            "Unsicherer Dateiname im Ressourcen-Manifest: '{name}'"
        ))),
    }
}

fn validate_single_hash(entry_name: &str, url: &str, sha256: &str) -> Result<(), CoreError> {
    if url.trim().is_empty() {
        return Err(CoreError::InvalidPath(format!(
            "Für '{entry_name}' fehlt in assets/resources.toml eine gültige Download-URL."
        )));
    }
    let clean = sha256.trim();
    if clean.is_empty() || clean.chars().all(|c| c == '0') {
        return Err(CoreError::InvalidPath(format!(
            "Für '{entry_name}' ist in assets/resources.toml noch kein verifizierter SHA-256-Hash hinterlegt. Download aus Sicherheitsgründen gestoppt."
        )));
    }
    if clean.len() != 64 || !clean.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(CoreError::InvalidPath(format!(
            "Ungültiger erwarteter SHA-256-Hash für '{entry_name}' (64 Hex-Zeichen erforderlich)."
        )));
    }
    Ok(())
}

/// Prüft, ob eine Ressourcen-ID ausschließlich sichere ASCII-Zeichen enthält.
/// Einzelne Punkte (z. B. `parakeet-tdt-0.6b-v3-int8`) sind erlaubt; führende/abschließende
/// Punkte sowie `..` werden zum Schutz vor Pfad-Traversal abgelehnt.
pub fn validate_resource_id(id: &str) -> Result<(), CoreError> {
    if id.is_empty()
        || id.starts_with('.')
        || id.ends_with('.')
        || id.contains("..")
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err(CoreError::InvalidPath(format!(
            "Ungültige Ressourcen-ID '{id}': erlaubt sind nur ASCII-Buchstaben, Ziffern, '-', '_' und einzelne '.'."
        )));
    }
    Ok(())
}

/// Prüft URLs, Dateinamen und SHA-256-Hashes eines Ressourcen-Eintrags vor dem Download.
pub fn validate_resource_entry_hashes(entry: &ResourceEntry) -> Result<(), CoreError> {
    validate_resource_id(&entry.id)?;
    if entry.rolling && entry.files.is_empty() {
        let url = entry.url.trim();
        if !url.starts_with("https://") {
            return Err(CoreError::InvalidPath(format!(
                "Rollierende Ressource '{}' muss eine HTTPS-URL verwenden.",
                entry.name
            )));
        }
        return Ok(());
    }
    if entry.files.is_empty() {
        return validate_single_hash(&entry.name, &entry.url, &entry.sha256);
    }
    for spec in &entry.files {
        let safe_name = validate_safe_filename(&spec.filename)?;
        let label = format!("{} ({safe_name})", entry.name);
        validate_single_hash(&label, &spec.url, &spec.sha256)?;
    }
    Ok(())
}

fn move_file_with_fallback(src: &Path, dst: &Path) -> Result<(), CoreError> {
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    fs::copy(src, dst).map_err(|source| CoreError::Io {
        path: dst.to_path_buf(),
        source,
    })?;
    let _ = fs::remove_file(src);
    Ok(())
}

fn receipt_path(data_dir: &Path, entry: &ResourceEntry) -> Result<PathBuf, CoreError> {
    validate_resource_id(&entry.id)?;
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
    let hw = crate::hardware::detect_hardware_profile();
    let rec = crate::hardware::recommend_for_hardware(&hw);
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
                            let all_exist = !receipt.files.is_empty()
                                && receipt
                                    .files
                                    .iter()
                                    .all(|f| target_root.join(f).exists());
                            if all_exist {
                                installed = true;
                                local_path = Some(target_root.to_string_lossy().into_owned());
                            }
                        }
                    }
                }
            }
        }
        let is_speech_rec = rec.recommended_speech_ids.iter().any(|id| id == &entry.id);
        let is_llm_rec = rec.recommended_text_core_ids.iter().any(|id| id == &entry.id);
        let recommended = is_speech_rec || is_llm_rec;
        let recommendation_reason = if is_speech_rec {
            Some(rec.speech_note.clone())
        } else if is_llm_rec {
            Some(format!(
                "{} (Backend: {})",
                rec.text_core_note, rec.recommended_text_core_backend
            ))
        } else {
            None
        };
        out.push(ResourceStatusDto {
            entry,
            installed,
            local_path,
            recommended,
            recommendation_reason,
        });
    }

    Ok(out)
}

/// Berechnet SHA-256 einer Datei (streaming) und liefert den 64-stelligen Hex-String.
pub fn compute_sha256_file(path: &Path) -> Result<String, CoreError> {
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
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect::<String>())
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
    let actual = compute_sha256_file(path)?;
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
    validate_resource_id(&entry.id)?;
    let subdir = validate_subdir(&entry.target_subdir)?;

    let verified_sha256 = if entry.rolling {
        if !entry.url.trim().starts_with("https://") {
            let _ = fs::remove_file(tmp_file);
            return Err(CoreError::InvalidPath(format!(
                "Rollierende Ressource '{}' muss eine HTTPS-URL verwenden.",
                entry.name
            )));
        }
        match compute_sha256_file(tmp_file) {
            Ok(h) => h,
            Err(err) => {
                let _ = fs::remove_file(tmp_file);
                return Err(err);
            }
        }
    } else {
        match verify_sha256_file(tmp_file, &entry.sha256) {
            Ok(h) => h,
            Err(err) => {
                let _ = fs::remove_file(tmp_file);
                return Err(err);
            }
        }
    };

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
        sha256: verified_sha256,
        files: installed_files,
    };
    let content = toml::to_string_pretty(&receipt)?;
    fs::write(&rp, content.as_bytes()).map_err(|source| CoreError::Io { path: rp, source })?;

    Ok(canon_target)
}

/// Verifiziert mehrere heruntergeladene Einzeldateien per SHA-256 und installiert sie
/// gemeinsam in `<data_dir>/<target_subdir>/` inkl. Receipt.
pub fn install_verified_resource_files(
    entry: &ResourceEntry,
    downloaded_files: &[(ResourceFileSpec, PathBuf)],
    data_dir: &Path,
) -> Result<PathBuf, CoreError> {
    let cleanup_all = || {
        for (_, tmp) in downloaded_files {
            let _ = fs::remove_file(tmp);
        }
    };

    if let Err(err) = validate_resource_id(&entry.id) {
        cleanup_all();
        return Err(err);
    }
    let subdir = match validate_subdir(&entry.target_subdir) {
        Ok(s) => s,
        Err(err) => {
            cleanup_all();
            return Err(err);
        }
    };
    if entry.files.is_empty() || downloaded_files.len() != entry.files.len() {
        cleanup_all();
        return Err(CoreError::InvalidPath(format!(
            "Unvollständiger Multi-File-Download für '{}'.",
            entry.name
        )));
    }

    let mut verified: Vec<(String, String, &Path)> = Vec::with_capacity(downloaded_files.len());
    for (spec, tmp_file) in downloaded_files {
        let safe_name = match validate_safe_filename(&spec.filename) {
            Ok(n) => n,
            Err(err) => {
                cleanup_all();
                return Err(err);
            }
        };
        let actual_hash = match verify_sha256_file(tmp_file, &spec.sha256) {
            Ok(h) => h,
            Err(err) => {
                cleanup_all();
                return Err(err);
            }
        };
        verified.push((safe_name, actual_hash, tmp_file.as_path()));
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

    let mut installed_files = Vec::with_capacity(verified.len());
    let mut hash_entries = Vec::with_capacity(verified.len());
    for (safe_name, actual_hash, tmp_file) in verified {
        let dst = canon_target.join(&safe_name);
        if dst.exists() {
            let _ = fs::remove_file(&dst);
        }
        move_file_with_fallback(tmp_file, &dst)?;
        installed_files.push(safe_name.clone());
        hash_entries.push((safe_name, actual_hash));
    }

    hash_entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut combined = Sha256::new();
    for (name, h) in &hash_entries {
        combined.update(name.as_bytes());
        combined.update(b":");
        combined.update(h.as_bytes());
        combined.update(b"\n");
    }
    let combined_hex = combined
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();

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
        sha256: combined_hex,
        files: installed_files,
    };
    let content = toml::to_string_pretty(&receipt)?;
    fs::write(&rp, content.as_bytes()).map_err(|source| CoreError::Io { path: rp, source })?;

    Ok(canon_target)
}

/// Entfernt eine installierte Ressource anhand ihres Receipts sicher aus `<data_dir>/`.
pub fn remove_resource(assets_dir: &Path, data_dir: &Path, id: &str) -> Result<(), CoreError> {
    validate_resource_id(id)?;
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
            rolling: false,
            files: Vec::new(),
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
            rolling: false,
            files: Vec::new(),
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

    #[test]
    fn multi_file_resource_install_status_and_remove_roundtrip() {
        let root = tmp_dir("multifile");
        let assets = root.join("assets");
        let data = root.join("data");
        fs::create_dir_all(&assets).unwrap();

        let tmp1 = root.join("a.part");
        let tmp2 = root.join("b.part");
        fs::write(&tmp1, b"model-weights").unwrap();
        fs::write(&tmp2, b"vocab-tokens").unwrap();

        let spec1 = ResourceFileSpec {
            filename: "encoder.onnx".to_string(),
            url: "https://example.com/encoder.onnx".to_string(),
            sha256: sha256_hex(b"model-weights"),
            size_bytes: 13,
        };
        let spec2 = ResourceFileSpec {
            filename: "vocab.txt".to_string(),
            url: "https://example.com/vocab.txt".to_string(),
            sha256: sha256_hex(b"vocab-tokens"),
            size_bytes: 12,
        };

        let entry = ResourceEntry {
            id: "demo-multi".to_string(),
            category: "speech".to_string(),
            name: "Demo Multi".to_string(),
            version: "1.0".to_string(),
            license: "MIT".to_string(),
            url: String::new(),
            sha256: String::new(),
            target_subdir: "models/speech/demo-multi".to_string(),
            archive: "none".to_string(),
            size_bytes: 25,
            rolling: false,
            files: vec![spec1.clone(), spec2.clone()],
        };
        validate_resource_entry_hashes(&entry).unwrap();

        let manifest_toml = toml::to_string_pretty(&ResourceManifest {
            resource: vec![entry.clone()],
        })
        .unwrap();
        fs::write(assets.join(RESOURCES_MANIFEST_NAME), manifest_toml).unwrap();

        let downloaded = vec![(spec1, tmp1), (spec2, tmp2)];
        install_verified_resource_files(&entry, &downloaded, &data).unwrap();
        assert!(data.join("models/speech/demo-multi/encoder.onnx").is_file());
        assert!(data.join("models/speech/demo-multi/vocab.txt").is_file());

        let list = list_resources_with_status(&assets, &data).unwrap();
        assert!(list[0].installed);

        // Unvollständige Installation darf nicht als installiert gelten
        fs::remove_file(data.join("models/speech/demo-multi/vocab.txt")).unwrap();
        let list_partial = list_resources_with_status(&assets, &data).unwrap();
        assert!(!list_partial[0].installed);

        remove_resource(&assets, &data, "demo-multi").unwrap();
        assert!(!data.join("models/speech/demo-multi/encoder.onnx").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn validate_resource_id_allows_single_dots_and_blocks_traversal() {
        assert!(validate_resource_id("parakeet-tdt-0.6b-v3-int8").is_ok());
        assert!(validate_resource_id("onnxruntime-win-x64").is_ok());
        assert!(validate_resource_id("../evil").is_err());
        assert!(validate_resource_id(".hidden").is_err());
        assert!(validate_resource_id("trailing.").is_err());
        assert!(validate_resource_id("a..b").is_err());
        assert!(validate_resource_id("").is_err());
    }

    #[test]
    fn rolling_https_resource_installs_and_records_computed_hash() {
        let root = tmp_dir("rolling");
        let assets = root.join("assets");
        let data = root.join("data");
        fs::create_dir_all(&assets).unwrap();

        let insecure = ResourceEntry {
            id: "demo-rolling-http".to_string(),
            category: "thesaurus".to_string(),
            name: "Insecure Rolling".to_string(),
            version: "nightly".to_string(),
            license: "LGPL-2.1".to_string(),
            url: "http://example.com/nightly.zip".to_string(),
            sha256: String::new(),
            target_subdir: "dicts".to_string(),
            archive: "zip".to_string(),
            size_bytes: 0,
            rolling: true,
            files: Vec::new(),
        };
        assert!(validate_resource_entry_hashes(&insecure).is_err());

        let tmp_zip = root.join("nightly.zip");
        {
            let f = File::create(&tmp_zip).unwrap();
            let mut w = ZipWriter::new(f);
            w.start_file("openthesaurus.txt", SimpleFileOptions::default()).unwrap();
            w.write_all(b"Haus;Heim;Gebaeude").unwrap();
            w.finish().unwrap();
        }
        let expected_hash = sha256_hex(&fs::read(&tmp_zip).unwrap());

        let entry = ResourceEntry {
            id: "demo-rolling-https".to_string(),
            category: "thesaurus".to_string(),
            name: "Demo Rolling".to_string(),
            version: "nightly".to_string(),
            license: "LGPL-2.1".to_string(),
            url: "https://example.com/nightly.zip".to_string(),
            sha256: String::new(),
            target_subdir: "dicts".to_string(),
            archive: "zip".to_string(),
            size_bytes: 0,
            rolling: true,
            files: Vec::new(),
        };
        validate_resource_entry_hashes(&entry).unwrap();
        install_verified_resource_from_file(&entry, &tmp_zip, &data).unwrap();
        assert!(data.join("dicts").join("openthesaurus.txt").is_file());

        let rp = receipt_path(&data, &entry).unwrap();
        let receipt: InstallReceipt = toml::from_str(&fs::read_to_string(&rp).unwrap()).unwrap();
        assert_eq!(receipt.sha256, expected_hash);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn bundled_resources_manifest_has_no_placeholder_hashes() {
        let assets_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let entries = load_resource_manifest(&assets_dir).unwrap();
        assert!(!entries.is_empty());
        for entry in &entries {
            assert!(
                validate_resource_entry_hashes(entry).is_ok(),
                "Ungültiger Eintrag in assets/resources.toml: {}",
                entry.id
            );
        }
    }
}
