use std::fs;
use std::path::Path;

use crate::error::CoreError;

const UTF8_BOM: char = '\u{feff}';

/// Liest eine Manuskriptdatei als reines UTF-8 (ohne führendes BOM).
pub fn read_manuscript(path: &Path) -> Result<String, CoreError> {
    let raw = fs::read_to_string(path).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(raw.strip_prefix(UTF8_BOM).unwrap_or(&raw).to_string())
}

/// Schreibt eine Manuskriptdatei als reines UTF-8 ohne jeglichen Layout-Code.
pub fn write_manuscript(path: &Path, content: &str) -> Result<(), CoreError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|source| CoreError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }
    fs::write(path, content.as_bytes()).map_err(|source| CoreError::Io {
        path: path.to_path_buf(),
        source,
    })
}
