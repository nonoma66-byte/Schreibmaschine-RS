use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::settings::validate_id;

/// Auflösungs-Ebene einer Ressource (absteigende Priorität: Project > User > Builtin).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceLayer {
    Project,
    User,
    Builtin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedResource {
    pub path: PathBuf,
    pub layer: ResourceLayer,
}

/// Generischer 3-Ebenen-Auflöser für erweiterbare Ressourcen (`themes`, `dicts`, `csl`, `icc`,
/// `setzkasten`, `templates`) mit striktem Path-Traversal- und Symlink-Schutz.
#[derive(Debug, Clone)]
pub struct ResourceResolver {
    project_dir: Option<PathBuf>,
    data_dir: PathBuf,
    assets_dir: PathBuf,
}

impl ResourceResolver {
    pub fn new(project_dir: Option<PathBuf>, data_dir: PathBuf, assets_dir: PathBuf) -> Self {
        Self {
            project_dir,
            data_dir,
            assets_dir,
        }
    }

    fn layer_roots(&self) -> Vec<(ResourceLayer, &Path)> {
        let mut out = Vec::with_capacity(3);
        if let Some(ref project) = self.project_dir {
            out.push((ResourceLayer::Project, project.as_path()));
        }
        out.push((ResourceLayer::User, self.data_dir.as_path()));
        out.push((ResourceLayer::Builtin, self.assets_dir.as_path()));
        out
    }

    /// Löst `<kategorie>/<rel_path>` in fester Reihenfolge auf:
    /// 1. `<projekt>/<kategorie>/<rel_path>`
    /// 2. `<data_dir>/<kategorie>/<rel_path>`
    /// 3. `assets/<kategorie>/<rel_path>`
    pub fn resolve(
        &self,
        category: &str,
        rel_path: &str,
    ) -> Result<Option<ResolvedResource>, CoreError> {
        validate_id(category)?;
        let rel = validate_relative_path(rel_path)?;

        for (layer, root) in self.layer_roots() {
            let base = root.join(category);
            if !base.exists() {
                continue;
            }
            let candidate = base.join(&rel);
            if !candidate.exists() {
                continue;
            }
            let canon_base = base.canonicalize().map_err(|source| CoreError::Io {
                path: base.clone(),
                source,
            })?;
            let canon_candidate = candidate.canonicalize().map_err(|source| CoreError::Io {
                path: candidate.clone(),
                source,
            })?;
            if !canon_candidate.starts_with(&canon_base) {
                return Err(CoreError::InvalidPath(format!(
                    "Ressourcenpfad '{rel_path}' verlässt den erlaubten Ordner '{}'.",
                    base.display()
                )));
            }
            return Ok(Some(ResolvedResource {
                path: canon_candidate,
                layer,
            }));
        }

        Ok(None)
    }

    /// Liefert alle existierenden Ordner für `<kategorie>` in Prioritätsreihenfolge.
    pub fn list_dirs(&self, category: &str) -> Result<Vec<(ResourceLayer, PathBuf)>, CoreError> {
        validate_id(category)?;
        let mut dirs = Vec::new();
        for (layer, root) in self.layer_roots() {
            let dir = root.join(category);
            if dir.is_dir() {
                dirs.push((layer, dir));
            }
        }
        Ok(dirs)
    }
}

fn validate_relative_path(rel_path: &str) -> Result<PathBuf, CoreError> {
    if rel_path.is_empty() || rel_path.contains('\0') {
        return Err(CoreError::InvalidPath(
            "Ressourcenpfad darf nicht leer sein oder Null-Bytes enthalten.".to_string(),
        ));
    }
    let normalized = rel_path.replace('\\', "/");
    let path = Path::new(&normalized);
    if path.is_absolute() {
        return Err(CoreError::InvalidPath(format!(
            "Absoluter Ressourcenpfad nicht erlaubt: '{rel_path}'"
        )));
    }
    let mut clean = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => clean.push(part),
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CoreError::InvalidPath(format!(
                    "Unsicherer Ressourcenpfad nicht erlaubt: '{rel_path}'"
                )));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(CoreError::InvalidPath(format!(
            "Ressourcenpfad enthält keine gültige Komponente: '{rel_path}'"
        )));
    }
    Ok(clean)
}
