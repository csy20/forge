use fs_extra::dir::{copy, CopyOptions};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ForgeError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Template '{0}' not found")]
    TemplateNotFound(String),

    #[error("Project '{0}' already exists")]
    ProjectExists(String),

    #[error("Failed to copy template: {0}")]
    CopyError(String),

    #[error("Project not found in current directory")]
    ProjectNotFound,

    #[error("No template configured in forge.toml")]
    NoTemplateConfigured,
}

pub fn create_directory(path: &Path) -> Result<(), ForgeError> {
    fs::create_dir_all(path)?;
    Ok(())
}

pub fn write_file(path: &Path, content: &str) -> Result<(), ForgeError> {
    if let Some(parent) = path.parent() {
        create_directory(parent)?;
    }
    fs::write(path, content)?;
    Ok(())
}

pub fn copy_directory_recursive(from: &Path, to: &Path) -> Result<(), ForgeError> {
    create_directory(to)?;

    let mut options = CopyOptions::new();
    options.overwrite = true;
    options.copy_inside = true;

    copy(from, to, &options).map_err(|e| ForgeError::CopyError(e.to_string()))?;
    Ok(())
}

pub fn remove_directory_recursive(path: &Path) -> Result<(), ForgeError> {
    if path.exists() {
        fs::remove_dir_all(path)?;
    }
    Ok(())
}

pub fn replace_placeholders(content: &str, variables: &HashMap<String, String>) -> String {
    let mut result = content.to_string();
    for (key, value) in variables {
        let placeholder = format!("{{{}}}", key);
        result = result.replace(&placeholder, value);
    }
    result
}

pub fn find_project_root() -> Result<PathBuf, ForgeError> {
    let current = std::env::current_dir()?;
    let mut path = current.as_path();

    loop {
        if path.join("forge.toml").exists() {
            return Ok(path.to_path_buf());
        }
        match path.parent() {
            Some(parent) => {
                if parent == Path::new("/") {
                    break;
                }
                path = parent;
            }
            None => break,
        }
    }

    Err(ForgeError::ProjectNotFound)
}

pub fn read_forge_config(project_path: &Path) -> Result<HashMap<String, String>, ForgeError> {
    let config_path = project_path.join("forge.toml");
    if !config_path.exists() {
        return Err(ForgeError::NoTemplateConfigured);
    }

    let content = fs::read_to_string(&config_path)?;
    let mut variables = HashMap::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let value = value.trim().trim_matches('"').trim_matches('\'');
            variables.insert(key.to_string(), value.to_string());
        }
    }

    Ok(variables)
}
