use crate::utils::{replace_placeholders, ForgeError};
use rust_embed::RustEmbed;
use std::collections::HashMap;
use std::path::Path;

#[derive(RustEmbed)]
#[folder = "src/templates/"]
pub struct Templates;

pub fn get_template_names() -> Vec<&'static str> {
    vec!["node-express", "react-vite", "rust-lib", "fullstack"]
}

pub fn template_exists(name: &str) -> bool {
    get_template_names().contains(&name)
}

pub fn extract_template(
    name: &str,
    dest: &Path,
    variables: &HashMap<String, String>,
) -> Result<(), ForgeError> {
    let prefix = format!("{}/", name);

    for file in Templates::iter() {
        if let Some(path) = file.strip_prefix(&prefix) {
            let content = Templates::get(&file)
                .ok_or_else(|| ForgeError::TemplateNotFound(name.to_string()))?;

            let content_str = std::str::from_utf8(&content.data)
                .map_err(|_| ForgeError::TemplateNotFound(name.to_string()))?;
            let processed = replace_placeholders(content_str, variables);

            let dest_path = dest.join(path);
            crate::utils::write_file(&dest_path, &processed)?;
        }
    }

    Ok(())
}

pub fn get_template_description(name: &str) -> &'static str {
    match name {
        "node-express" => "Node.js + Express + TypeScript",
        "react-vite" => "React + Vite + TypeScript",
        "rust-lib" => "Rust library crate",
        "fullstack" => "React frontend + Express backend (monorepo)",
        _ => "Unknown template",
    }
}
